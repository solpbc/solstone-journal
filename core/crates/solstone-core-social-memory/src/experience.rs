// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The owner-local selection and the public value it produces. A projection
//! is assembled field by field; no journal object is serialized to the host.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use jiff::{Timestamp, civil::DateTime, tz::TimeZone};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_facets::{
    ActivityRef, HydratedActivity, HydratedExperience, HydratedMedia, HydratedSegmentEvidence,
    MembershipSource, ShareDetailPolicy, project_experience_for_share,
};

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Mask {
    pub people: BTreeSet<String>,
    pub places: BTreeSet<String>,
    pub moments: BTreeSet<String>,
    pub media: BTreeSet<String>,
    pub activities: BTreeSet<ActivityRef>,
    pub activity_text: BTreeSet<ActivityRef>,
    pub segment_text: BTreeSet<String>,
}

fn segment_ref(ev: &HydratedSegmentEvidence) -> String {
    format!("{}/{}/{}", ev.day, ev.stream, ev.segment)
}

fn live(h: &HydratedExperience) -> impl Iterator<Item = &HydratedActivity> {
    h.hydrated
        .activities
        .iter()
        .filter(|a| !a.missing && !a.hidden)
}

pub(crate) fn has_activity(
    set: &BTreeSet<ActivityRef>,
    target: &ActivityRef,
    primary: &str,
) -> bool {
    let key = target.key(primary);
    set.iter().any(|item| item.key(primary) == key)
}

impl Mask {
    pub fn left_out(&self) -> usize {
        self.people.len()
            + self.places.len()
            + self.moments.len()
            + self.media.len()
            + self.activities.len()
    }

    /// Validate a new choice. Existing leave-outs survive temporary disappearance.
    pub fn validate(&self, h: &HydratedExperience) -> bool {
        self.validate_with_existing(h, None)
    }

    /// Validate a mask update against `h`, allowing leave-outs that were already
    /// stored on `existing` to survive if a later recompose dropped or renumbered them.
    pub fn validate_with_existing(&self, h: &HydratedExperience, existing: Option<&Mask>) -> bool {
        let primary = &h.experience.primary_facet;
        self.people.iter().all(|id| {
            existing.is_some_and(|e| e.people.contains(id))
                || h.hydrated
                    .people
                    .iter()
                    .chain(&h.hydrated.about)
                    .any(|p| &p.entity_id == id)
        }) && self.places.iter().all(|name| {
            existing.is_some_and(|e| e.places.contains(name))
                || h.experience.locations.contains(name)
        }) && self.moments.iter().all(|id| {
            existing.is_some_and(|e| e.moments.contains(id))
                || h.experience.moments.iter().any(|m| &m.id == id)
        }) && self.media.iter().all(|id| {
            // Also one that can't be read now: it may be again, and must stay out then.
            existing.is_some_and(|e| e.media.contains(id))
                || h.experience
                    .moments
                    .iter()
                    .any(|m| m.media_refs.contains(id))
        }) && self.activities.iter().all(|id| {
            existing.is_some_and(|e| has_activity(&e.activities, id, primary))
                || live(h).any(|a| a.ref_item.key(primary) == id.key(primary))
        }) && self
            .activity_text
            .iter()
            .all(|id| live(h).any(|a| a.ref_item.key(primary) == id.key(primary)))
            && self
                .segment_text
                .iter()
                .all(|id| live(h).any(|a| a.segment_evidence.iter().any(|e| segment_ref(e) == *id)))
    }
}

/// Binds a text opt-in to the precise words selected, a photo to the description
/// the owner was shown with it, and an activity to its heading. The digests and
/// references stay in the sending journal alongside the mask.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ApprovedWords {
    #[serde(default)]
    names: BTreeMap<String, String>,
    activities: Vec<(ActivityRef, String)>,
    segments: BTreeMap<String, String>,
    #[serde(default)]
    photos: BTreeMap<String, String>,
    /// `None` when an older journal saved it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    headings: Option<Vec<(ActivityRef, String)>>,
}

/// The heading an activity goes with, as it goes. A locally displayed title can be
/// a fallback to the private description.
fn heading(a: &HydratedActivity) -> Option<String> {
    let line = a.title.lines().next().unwrap_or_default();
    truncate_text(line, 300, 3000).filter(|_| a.title != a.description)
}

/// An activity's heading as the share sheet showed it.
#[derive(Debug, Clone, Deserialize)]
pub struct ShownHeading {
    #[serde(rename = "ref")]
    pub activity: ActivityRef,
    pub title: String,
}

impl ShownHeading {
    pub fn is(&self, a: &HydratedActivity, primary: &str) -> bool {
        self.activity.key(primary) == a.ref_item.key(primary)
    }
}

fn digest(text: &str) -> String {
    crate::record::hex(&Sha256::digest(text.as_bytes()))
}

/// Only a visible, included activity can support a name. Older people
/// lists can predate participation rows.
pub(crate) fn supported(h: &HydratedExperience, mask: &Mask, id: &str) -> bool {
    let primary = &h.experience.primary_facet;
    !mask.people.contains(id)
        && h.hydrated.name_sources.get(id).is_none_or(|sources| {
            live(h).any(|a| {
                sources
                    .iter()
                    .any(|s| s.key(primary) == a.ref_item.key(primary))
                    && !has_activity(&mask.activities, &a.ref_item, primary)
            })
        })
}

impl ApprovedWords {
    pub fn with_names(mut self, names: BTreeMap<String, (String, String, bool)>) -> Self {
        self.names = names
            .into_iter()
            .map(|(id, (kind, name, sourced))| (id, digest(&format!("{sourced}\0{kind}\0{name}"))))
            .collect();
        self
    }

    pub fn showed(&self, p: &solstone_core_facets::HydratedPerson, h: &HydratedExperience) -> bool {
        // A name that lost its last source is not an older unsourced list.
        let sourced = h.hydrated.name_sources.contains_key(&p.entity_id);
        self.names
            .get(&p.entity_id)
            .is_some_and(|d| *d == digest(&format!("{sourced}\0{}\0{}", p.entity_type, p.name)))
    }

    pub fn selected(mask: &Mask, h: &HydratedExperience) -> Self {
        let primary = &h.experience.primary_facet;
        let mut words = Self::default();
        for a in live(h) {
            if has_activity(&mask.activity_text, &a.ref_item, primary) && !a.description.is_empty()
            {
                words
                    .activities
                    .push((a.ref_item.clone(), digest(&a.description)));
            }
            for ev in &a.segment_evidence {
                let key = segment_ref(ev);
                if mask.segment_text.contains(&key)
                    && let Some(text) = &ev.summary
                {
                    words.segments.insert(key, digest(text));
                }
            }
        }
        words
    }

    /// `shown` holds the description the owner saw with each photo, by media ref:
    /// empty for one that had none.
    pub fn with_photo_text(
        mut self,
        shown: &BTreeMap<String, String>,
        h: &HydratedExperience,
    ) -> Self {
        self.photos = h
            .hydrated
            .media
            .iter()
            .filter_map(|m| Some((m.media_ref.clone(), digest(shown.get(&m.media_ref)?))))
            .collect();
        self
    }

    /// `shown` holds each heading the owner saw as one that goes.
    pub fn with_headings(mut self, shown: &[ShownHeading], h: &HydratedExperience) -> Self {
        let primary = &h.experience.primary_facet;
        self.approve_headings(h, |a| {
            shown
                .iter()
                .any(|shown| shown.is(a, primary) && shown.title == a.title)
        });
        self
    }

    /// Each heading as `h` has it was sent, with nothing left out.
    pub fn headings_sent(&mut self, h: &HydratedExperience) {
        self.approve_headings(h, |_| true);
    }

    fn approve_headings(
        &mut self,
        h: &HydratedExperience,
        seen: impl Fn(&HydratedActivity) -> bool,
    ) {
        let seen = live(h).filter(|a| seen(a));
        let headings = seen.filter_map(|a| Some((a.ref_item.clone(), digest(&heading(a)?))));
        self.headings = Some(headings.collect());
    }

    /// Whether `a` would go with a heading that isn't the owner's, and that they
    /// weren't shown as one that goes. An older journal could give an activity the
    /// owner's title for another and not say so, so in what it saved, any is new.
    pub fn new_heading(&self, a: &HydratedActivity, primary: &str) -> bool {
        let own = a.title_own && !self.headings_unknown();
        let Some(heading) = heading(a).filter(|_| !own) else {
            return false;
        };
        let now = digest(&heading);
        let mut seen = self.headings.iter().flatten();
        !seen.any(|(act, was)| act.key(primary) == a.ref_item.key(primary) && *was == now)
    }

    /// Whether the owner was shown a heading of `act`, or it was sent with one.
    pub fn has_heading_of(&self, act: &ActivityRef, primary: &str) -> bool {
        let mut seen = self.headings.iter().flatten();
        seen.any(|(had, _)| had.key(primary) == act.key(primary))
    }

    /// Whether an older journal saved this, and sent each heading as it was.
    pub fn headings_unknown(&self) -> bool {
        self.headings.is_none()
    }

    /// The photo as it goes. The journal can rewrite a description at any time,
    /// so it goes only while it still says what the owner was shown.
    pub fn describe(&self, mut image: Value, media: &HydratedMedia) -> Value {
        if self.photos.get(&media.media_ref) == Some(&digest(&media.caption)) {
            words(&mut image, "alt", &media.caption, 2000, 20_000);
        }
        image
    }

    pub fn reconcile(&self, mask: &mut Mask, h: &HydratedExperience) {
        let primary = &h.experience.primary_facet;
        let current = Self::selected(mask, h);
        mask.activity_text.retain(|r| {
            let key = r.key(primary);
            current.activities.iter().any(|(cur_ref, cur_hash)| {
                cur_ref.key(primary) == key
                    && self.activities.iter().any(|(old_ref, old_hash)| {
                        old_ref.key(primary) == key && old_hash == cur_hash
                    })
            })
        });
        mask.segment_text.retain(|r| {
            current
                .segments
                .get(r)
                .is_some_and(|hash| self.segments.get(r) == Some(hash))
        });
    }
}

fn utc_with(zone: &TimeZone, text: &str, latest: bool) -> Result<Timestamp, &'static str> {
    if let Ok(t) = text.parse::<Timestamp>() {
        return Ok(t);
    }
    let civil: DateTime = text
        .replace(' ', "T")
        .parse()
        .map_err(|_| "journal.window.facets.experiences.error.invalid.experience.time")?;
    if latest && let Some(zoned) = solstone_core_time::from_local(zone, civil).latest() {
        return Ok(zoned.timestamp());
    }
    zone.to_ambiguous_zoned_datetime(civil)
        .compatible()
        .map(|d| d.timestamp())
        .map_err(|_| "journal.window.facets.experiences.error.invalid.experience.time")
}

fn truncate_text(value: &str, max_chars: usize, max_bytes: usize) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return None;
    }
    let mut out = String::new();
    for ch in trimmed.chars().take(max_chars) {
        if out.len() + ch.len_utf8() > max_bytes {
            break;
        }
        out.push(ch);
    }
    let out = out.trim().to_owned();
    (!out.is_empty()).then_some(out)
}

fn words(obj: &mut Value, field: &str, value: &str, max_chars: usize, max_bytes: usize) {
    let value = value.trim();
    if !value.is_empty()
        && !value.contains("/app/transcripts/")
        && !value.contains("/app/memories/")
        && !value.starts_with("exp_")
        && let Some(clean) = truncate_text(value, max_chars, max_bytes)
    {
        obj[field] = clean.into();
    }
}

fn items(obj: &mut Value, field: &str, values: Vec<Value>) {
    if !values.is_empty() {
        obj[field] = values.into();
    }
}

/// When something started and, if it says, ended.
type Span = (Timestamp, Option<Timestamp>);

fn span(zone: &TimeZone, start: &str, end: &str) -> Result<Span, &'static str> {
    let start = utc_with(zone, start, false)?;
    if end.is_empty() {
        return Ok((start, None));
    }
    let mut end_ts = utc_with(zone, end, false)?;
    if end_ts < start {
        end_ts = utc_with(zone, end, true)?;
    }
    if end_ts < start {
        return Err("journal.window.facets.experiences.error.invalid.experience.time.range");
    }
    Ok((start, Some(end_ts)))
}

fn times(zone: &TimeZone, start: &str, end: &str) -> Result<Value, &'static str> {
    Ok(as_times(span(zone, start, end)?))
}

fn as_times((start, end): Span) -> Value {
    let mut item = json!({"startedAt": start.to_string()});
    if let Some(end) = end {
        item["endedAt"] = end.to_string().into();
    }
    item
}

/// When the whole of a share was: from the activities it may tell of and the moments
/// that go. The experience's own times count activities the owner hid, so they are
/// never used. With nothing to go by it is noon of its day, as another time zone
/// could read midnight as the day before.
fn overall<'a>(
    zone: &TimeZone,
    anchor_day: &str,
    going: impl Iterator<Item = (&'a str, &'a str)>,
) -> Result<Span, &'static str> {
    let known: Vec<Span> = going
        .filter_map(|(start, end)| span(zone, start, end).ok())
        .collect();
    let Some(first) = known.iter().map(|(start, _)| *start).min() else {
        let noon = solstone_core_time::parse_day(anchor_day)
            .and_then(|day| {
                zone.to_ambiguous_zoned_datetime(day.at(12, 0, 0, 0))
                    .compatible()
                    .ok()
            })
            .ok_or("journal.window.facets.experiences.error.invalid.experience.time")?;
        return Ok((noon.timestamp(), None));
    };
    // One that doesn't say when it ended was still there when it started.
    let last = known.iter().map(|(start, end)| end.unwrap_or(*start)).max();
    let ended = known.iter().any(|(_, end)| end.is_some());
    Ok((first, last.filter(|_| ended)))
}

fn activity(
    journal: &Path,
    zone: &TimeZone,
    primary: &str,
    a: &HydratedActivity,
    mask: &Mask,
    id: &str,
    next_segment: &mut usize,
) -> Result<Value, &'static str> {
    let mut item = times(zone, &a.started_at, &a.ended_at)?;
    item["id"] = id.into();
    if let Some(heading) = heading(a) {
        words(&mut item, "title", &heading, 300, 3000);
    }
    if has_activity(&mask.activity_text, &a.ref_item, primary) {
        words(&mut item, "summary", &a.description, 2000, 20_000);
    }
    let mut segments = Vec::new();
    let start = utc_with(zone, &a.started_at, false)?;
    for ev in &a.segment_evidence {
        if segments.len() >= 200 {
            break;
        }
        // Two devices that recorded the same minutes give the same times.
        if !ev.recorded_on().iter().any(|stream| {
            solstone_core_segment::live_segment_dir(journal, &ev.day, stream, &ev.segment).is_some()
        }) {
            continue;
        }
        let mut day = ev.day.clone();
        let (mut s, mut e) = crate::record::segment_bounds(zone, &day, &ev.segment)
            .ok_or("journal.window.facets.experiences.error.invalid.experience.time")?;
        if s < start
            && start.to_zoned_datetime(zone.clone()).date()
                == s.to_zoned_datetime(zone.clone()).date()
            && s.to_zoned_datetime(zone.clone()).hour() < 4
            && start.to_zoned_datetime(zone.clone()).hour() >= 20
        {
            let next = s
                .to_zoned_datetime(zone.clone())
                .date()
                .tomorrow()
                .map_err(|_| "journal.window.facets.experiences.error.invalid.experience.time")?;
            day = solstone_core_time::day_key(next);
            (s, e) = crate::record::segment_bounds(zone, &day, &ev.segment)
                .ok_or("journal.window.facets.experiences.error.invalid.experience.time")?;
        }
        *next_segment += 1;
        let mut segment = json!({"id":format!("s{}", *next_segment), "startedAt":s.to_string(),"endedAt":e.to_string()});
        if mask.segment_text.contains(&segment_ref(ev))
            && let Some(text) = &ev.summary
        {
            words(&mut segment, "summary", text, 1500, 15_000);
        }
        segments.push(segment);
    }
    items(&mut item, "segments", segments);
    Ok(item)
}

/// How many moments a record holds.
const MOMENTS: usize = 100;

/// A hidden experience, or one that has lost all live activities, has no
/// space record. The caller retains the mask and record key locally.
pub fn project<E>(
    journal: &Path,
    h: &HydratedExperience,
    policy: ShareDetailPolicy,
    mask: &Mask,
    created: Timestamp,
    updated: Timestamp,
    mut image: impl FnMut(&HydratedMedia) -> Result<Option<Value>, E>,
) -> Result<Option<Value>, E>
where
    E: From<&'static str>,
{
    let exp = &h.experience;
    if exp.hidden || live(h).next().is_none() {
        return Ok(None);
    }
    let primary = &exp.primary_facet;
    let zone = solstone_core_journal_config::owner_zone(journal);
    let view = project_experience_for_share(h, policy);
    // The same for every tier, though only the fullest sends the activities themselves.
    let activities = live(h)
        .filter(|a| !has_activity(&mask.activities, &a.ref_item, primary))
        .map(|a| (a.started_at.as_str(), a.ended_at.as_str()));
    let moments = view.moments.iter().flatten();
    let moments = moments
        .filter(|moment| !mask.moments.contains(&moment.id))
        .take(MOMENTS)
        .map(|moment| (moment.started_at.as_str(), moment.ended_at.as_str()));
    let when = overall(&zone, &exp.anchor_day, activities.chain(moments)).map_err(E::from)?;
    let mut record = as_times(when);
    record["$type"] = crate::EXPERIENCE_COLLECTION.into();
    record["createdAt"] = created.to_string().into();
    record["updatedAt"] = updated.to_string().into();
    if let Some(name) = zone.iana_name() {
        record["timezone"] = name.into();
    }
    words(&mut record, "title", &view.title, 300, 3000);
    words(&mut record, "summary", &view.summary, 2000, 20_000);
    for (group, names) in [("people", &h.hydrated.people), ("about", &h.hydrated.about)] {
        items(
            &mut record,
            group,
            names
                .iter()
                .filter(|p| supported(h, mask, &p.entity_id) && p.name != p.entity_id)
                .filter_map(|p| truncate_text(&p.name, 120, 1200).map(|name| json!({"name": name})))
                .take(100)
                .collect(),
        );
    }
    items(
        &mut record,
        "locations",
        view.locations
            .iter()
            .filter(|p| !mask.places.contains(*p))
            .filter_map(|name| {
                truncate_text(name, 200, 2000).map(
                    |clean| json!({"$type": "app.solstone.memory.defs#placeName", "name": clean}),
                )
            })
            .take(10)
            .collect(),
    );
    let mut ids = BTreeMap::new();
    let mut activities = Vec::new();
    let mut next_segment = 0;
    for a in view.activities.unwrap_or_default() {
        if activities.len() >= 100 {
            break;
        }
        if !has_activity(&mask.activities, &a.ref_item, primary) {
            let id = format!("a{}", activities.len() + 1);
            let canonical_key = {
                let (facet, day, stream, act_id) = a.ref_item.key(primary);
                (
                    facet.to_owned(),
                    day.to_owned(),
                    stream.to_owned(),
                    act_id.to_owned(),
                )
            };
            activities.push(
                activity(journal, &zone, primary, &a, mask, &id, &mut next_segment)
                    .map_err(E::from)?,
            );
            ids.insert(canonical_key, id);
        }
    }
    items(&mut record, "activities", activities);
    let holds = &exp.owner_holds;
    let mut all_held = true;
    let mut moments = Vec::new();
    for moment in view.moments.unwrap_or_default() {
        if moments.len() >= MOMENTS {
            break;
        }
        if mask.moments.contains(&moment.id) {
            continue;
        }
        let mut item = times(&zone, &moment.started_at, &moment.ended_at).map_err(E::from)?;
        item["id"] = format!("m{}", moments.len() + 1).into();
        words(&mut item, "summary", &moment.summary, 1500, 15_000);
        items(
            &mut item,
            "activityIds",
            moment
                .activity_refs
                .iter()
                .filter_map(|r| {
                    let (facet, day, stream, act_id) = r.key(primary);
                    ids.get(&(
                        facet.to_owned(),
                        day.to_owned(),
                        stream.to_owned(),
                        act_id.to_owned(),
                    ))
                })
                .take(50)
                .map(|id| json!(id))
                .collect(),
        );
        let mut media = Vec::new();
        for id in &moment.media_refs {
            if media.len() >= 12 {
                break;
            }
            if !mask.media.contains(id)
                && let Some(m) = h
                    .hydrated
                    .media
                    .iter()
                    .find(|m| m.live && m.image_url.is_some() && &m.media_ref == id)
                && let Some(encoded) = image(m)?
            {
                media.push(encoded);
            }
        }
        items(&mut item, "media", media);
        all_held &= holds.moment_ids.contains(&moment.id);
        moments.push(item);
    }
    items(&mut record, "moments", moments);
    record["authorship"] = if exp.membership_source == MembershipSource::Owner
        && holds.title
        && holds.summary
        && all_held
    {
        "owner-written"
    } else if holds.title
        || holds.summary
        || holds.activities
        || !holds.moment_ids.is_empty()
        || !holds.excluded_activities.is_empty()
    {
        "owner-edited"
    } else {
        "journal-generated"
    }
    .into();
    Ok(Some(record))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_that_hold_a_link_into_the_journal_are_not_shared() {
        for (text, shared) in [
            ("Lunch with Alex", true),
            (
                "See [desk](/app/memories/20261031?stream=desk#120000_60)",
                false,
            ),
            (
                "See [desk](/app/transcripts/20261031?stream=desk#120000_60)",
                false,
            ),
        ] {
            let mut record = json!({});
            words(&mut record, "summary", text, 200, 800);
            assert_eq!(record.get("summary").is_some(), shared, "{text}");
        }
    }

    #[test]
    fn unnamed_activity_share() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config/journal.json"),
            r#"{"identity":{"timezone":"UTC"}}"#,
        )
        .unwrap();
        solstone_core_facets::create_facet(root, "work", "Work", "Work", "", "", None).unwrap();
        let row = json!({"id":"social_180000_600","activity":"social","segments":["180000_300"],"start":"18:00","end":"18:10"});
        let _ = solstone_core_facets::append_activity_record(
            root,
            "work",
            "20260304",
            row.as_object().unwrap().clone(),
        )
        .unwrap();
        let exp = json!({"id":"exp_20260304_walk","primary_facet":"work","anchor_day":"20260304","started_at":"2026-03-04T18:00:00","ended_at":"2026-03-04T18:10:00",
            "activities":[{"day":"20260304","stream":"","id":"social_180000_600"}]});
        let rest = std::cell::OnceCell::new();
        let share = |mask: &Mask| {
            let h = solstone_core_facets::hydrate_experience(
                root,
                serde_json::from_value(exp.clone()).unwrap(),
                None,
            );
            assert!(mask.validate(&h));
            super::project::<&'static str>(
                root,
                &h,
                ShareDetailPolicy::FullHydratedDetail,
                mask,
                Timestamp::UNIX_EPOCH,
                Timestamp::UNIX_EPOCH,
                |_| panic!(),
            )
            .unwrap()
            .map(|mut value| {
                assert_eq!(value["activities"][0]["id"], "a1");
                let segments = value["activities"][0]["segments"].take();
                // Finding the recordings changes nothing else that goes.
                assert_eq!(rest.get_or_init(|| value.clone()), &value);
                segments
            })
        };
        let times = Some(
            json!([{"id":"s1","startedAt":"2026-03-04T18:00:00Z","endedAt":"2026-03-04T18:05:00Z"}]),
        );
        assert_eq!(share(&Mask::default()), Some(Value::Null));

        let record = |device: &str| {
            let dir = root.join(format!("chronicle/20260304/{device}/180000_300"));
            std::fs::create_dir_all(dir.join("talents")).unwrap();
            std::fs::write(
                dir.join("talents/sense.json"),
                r#"{"activity_summary":"Dinner"}"#,
            )
            .unwrap();
            std::fs::write(dir.join("original.jpg"), b"image").unwrap();
            dir
        };
        // The times go. What was said goes only when the owner picks it.
        let watch = record("watch");
        assert_eq!(share(&Mask::default()), times);
        let picked = Mask {
            segment_text: ["20260304//180000_300".to_owned()].into(),
            ..Mask::default()
        };
        assert_eq!(share(&picked).unwrap()[0]["summary"], "Dinner");

        // A second device over the same minutes adds nothing, and its words can't be told apart.
        record("desk");
        assert_eq!(share(&Mask::default()), times);
        assert_eq!(share(&picked), times);

        // Once one is deleted, nothing of the activity goes until its record is rewritten.
        std::fs::write(watch.join("tombstone.json"), "{}").unwrap();
        assert_eq!(share(&Mask::default()), None);
    }

    #[test]
    fn full_projection_respects_local_selection_and_text_rewrites() {
        let journal = tempfile::tempdir().unwrap();
        let dir = journal.path();
        std::fs::create_dir(dir.join("config")).unwrap();
        std::fs::write(
            dir.join("config/journal.json"),
            r#"{"identity":{"timezone":"America/Denver"}}"#,
        )
        .unwrap();
        std::fs::create_dir_all(dir.join("chronicle/20261031/desk/235500_600")).unwrap();
        let a = json!({"day":"20261031","stream":"desk","id":"private-activity"});
        let media = "20261031/desk/235500_600";
        let start = "2026-10-31T23:55:00";
        let end = "2026-11-01T02:05:00";
        let mut h:HydratedExperience=serde_json::from_value(json!({
          "id":"exp_private","primary_facet":"work","anchor_day":"20261031","started_at":start,"ended_at":end,
          "locations":["Park"],"moments":[{"id":"moment-private","started_at":start,"ended_at":end,"summary":"Walked","activity_refs":[a],"media_refs":[media]}],
          "hydrated":{"people":[{"type":"Person","entity_id":"id-private","name":"Alex","aliases":["Lex"]}],
          "media":[{"media_ref":media,"day":"20261031","stream":"desk","segment":"235500_600","kind":"photo","caption":"Photo","image_url":"/app/transcripts/api/serve_file/original.jpg","live":true}],
          "activities":[{"ref":a,"facet":"work","activity":"activity-kind","title":"Walking","description":"Private activity words","started_at":start,"ended_at":end,"seg_count":1,"duration_min":120,"has_story":true,"hidden":false,"missing":false,
            "segment_evidence":[{"day":"20261031","stream":"desk","segment":"235500_600","transcript_url":"/app/transcripts/private","summary":"Private segment words"}]}]}
        })).unwrap();
        let blob_cid = {
            let hash =
                cid::multihash::Multihash::<64>::wrap(0x12, &Sha256::digest(b"photo")).unwrap();
            cid::Cid::new_v1(0x55, hash).to_string()
        };
        let project = |h: &HydratedExperience, mask: &Mask| {
            super::project::<&'static str>(
                dir,
                h,
                ShareDetailPolicy::FullHydratedDetail,
                mask,
                Timestamp::UNIX_EPOCH,
                Timestamp::UNIX_EPOCH,
                |_| {
                    Ok(Some(json!({
                        "$type": "app.solstone.memory.defs#image",
                        "mimeType": "image/jpeg",
                        "aspectRatio": {"width": 16, "height": 9},
                        "blob": {"$type": "blob", "ref": {"$link": blob_cid}, "mimeType": "image/jpeg", "size": 5}
                    })))
                },
            )
            .unwrap()
        };
        let original = project(&h, &Mask::default()).unwrap();
        assert!(crate::received::is_valid_experience_record(&original));
        assert_eq!(original["startedAt"], "2026-11-01T05:55:00Z");
        assert_eq!(original["endedAt"], "2026-11-01T09:05:00Z");
        assert_eq!(original["moments"][0]["activityIds"], json!(["a1"]));
        assert_eq!(original["moments"][0]["media"].as_array().unwrap().len(), 1);
        assert_eq!(original["activities"][0]["segments"][0]["id"], "s1");
        for private in [
            "exp_private",
            "private-activity",
            "id-private",
            "desk",
            "Private activity words",
            "Private segment words",
            "activity-kind",
            "detailLevel",
            "moment-private",
            "Lex",
        ] {
            assert!(!original.to_string().contains(private), "{private}");
        }
        let mut mask:Mask=serde_json::from_value(json!({"people":["id-private"],"places":["Park"],"moments":["moment-private"],"media":[media],"activities":[a],"activity_text":[a],"segment_text":[media]})).unwrap();
        assert!(mask.validate(&h));
        assert_eq!(mask.left_out(), 5);
        let masked = project(&h, &mask).unwrap();
        assert!(crate::received::is_valid_experience_record(&masked));
        for name in ["people", "locations", "moments", "activities"] {
            assert!(masked.get(name).is_none());
        }
        mask.activities.clear();
        let approved = ApprovedWords::selected(&mask, &h);
        let selected = project(&h, &mask).unwrap();
        assert_eq!(
            selected["activities"][0]["summary"],
            "Private activity words"
        );
        assert_eq!(
            selected["activities"][0]["segments"][0]["summary"],
            "Private segment words"
        );
        h.hydrated.activities[0].description = "Rewritten".into();
        h.hydrated.activities[0].segment_evidence[0].summary = None;
        approved.reconcile(&mut mask, &h);
        assert!(mask.activity_text.is_empty() && mask.segment_text.is_empty());
        h.hydrated.activities[0].hidden = true;
        assert!(project(&h, &mask).is_none());
        h.hydrated.activities[0].hidden = false;
        h.experience.hidden = true;
        assert!(project(&h, &mask).is_none());
        h.experience.hidden = false;
        assert_eq!(project(&h, &mask).unwrap()["activities"][0]["id"], "a1");
        h.hydrated.people.clear();
        assert!(!mask.validate(&h));
    }

    #[test]
    fn times_handles_dst_spring_forward_gap_and_fall_back_fold() {
        let denver = TimeZone::get("America/Denver").unwrap();
        // Spring-forward gap: 2026-03-08 02:30 does not exist in America/Denver.
        let gap = times(&denver, "2026-03-08T02:30:00", "2026-03-08T03:30:00").unwrap();
        assert_eq!(gap["startedAt"], "2026-03-08T09:30:00Z");
        assert_eq!(gap["endedAt"], "2026-03-08T09:30:00Z");
        // Fall-back fold: 2026-11-01 01:45 MDT -> 01:15 MST (30 minutes later).
        let fold = times(&denver, "2026-11-01T01:45:00", "2026-11-01T01:15:00").unwrap();
        assert_eq!(fold["startedAt"], "2026-11-01T07:45:00Z");
        assert_eq!(fold["endedAt"], "2026-11-01T08:15:00Z");
    }

    #[test]
    fn a_share_is_timed_by_instants_and_without_what_has_no_time() {
        let denver = TimeZone::get("America/Denver").unwrap();
        let told = |going: &[(&str, &str)]| {
            let (start, end) = overall(&denver, "20261101", going.iter().copied()).unwrap();
            [Some(start), end].map(|at| at.map_or_else(String::new, |at| at.to_string()))
        };
        // Half past midnight and one o'clock there. As text the second sorts first, and
        // the first ends last.
        let first = ("2026-11-01T06:30:00Z", "2026-11-01T06:40:00Z");
        let second = ("2026-11-01T01:00:00", "2026-11-01T01:10:00");
        let both = ["2026-11-01T06:30:00Z", "2026-11-01T07:10:00Z"];
        assert_eq!(told(&[first, second]), both);
        assert_eq!(told(&[("", ""), second, ("some time", ""), first]), both);

        // One with no end was still there when it started.
        let no_end = ("2026-11-01T09:00:00", "");
        let till_nine = ["2026-11-01T06:30:00Z", "2026-11-01T16:00:00Z"];
        assert_eq!(told(&[no_end, first]), till_nine);
        assert_eq!(told(&[no_end]), ["2026-11-01T16:00:00Z", ""]);

        let noon = ["2026-11-01T19:00:00Z", ""];
        assert_eq!(told(&[]), noon);
        assert_eq!(told(&[("", ""), ("some time", "")]), noon);
    }

    /// The stored times are wider than the one activity with a time, and aren't told.
    #[test]
    fn an_activity_with_no_time_leaves_the_others_to_say_when_a_share_was() {
        let journal = tempfile::tempdir().unwrap();
        std::fs::create_dir(journal.path().join("config")).unwrap();
        std::fs::write(
            journal.path().join("config/journal.json"),
            r#"{"identity":{"timezone":"UTC"}}"#,
        )
        .unwrap();
        let act = |id: &str, start: &str, end: &str| {
            json!({
                "ref": {"day": "20261120", "stream": "desk", "id": id}, "facet": "life",
                "activity": "walk", "title": "Walk", "description": "",
                "started_at": start, "ended_at": end, "seg_count": 1, "duration_min": 60,
                "has_story": false, "hidden": false, "missing": false, "segment_evidence": [],
            })
        };
        let share = |activities: Value| {
            let h: HydratedExperience = serde_json::from_value(json!({
                "id": "exp_walks", "primary_facet": "life", "anchor_day": "20261120",
                "started_at": "2026-11-20T08:00:00Z", "ended_at": "2026-11-20T18:00:00Z",
                "moments": [],
                "hydrated": {"people": [], "media": [], "activities": activities},
            }))
            .unwrap();
            super::project::<&'static str>(
                journal.path(),
                &h,
                ShareDetailPolicy::OverviewOnly,
                &Mask::default(),
                Timestamp::UNIX_EPOCH,
                Timestamp::UNIX_EPOCH,
                |_| Ok(None),
            )
            .unwrap()
            .unwrap()
        };
        let timed = act("a2", "2026-11-20T10:00:00Z", "2026-11-20T11:00:00Z");
        let sent = share(json!([act("a1", "", ""), timed]));
        assert_eq!(sent["startedAt"], "2026-11-20T10:00:00Z");
        assert_eq!(sent["endedAt"], "2026-11-20T11:00:00Z");

        let sent = share(json!([act("a1", "", "")]));
        assert_eq!(sent["startedAt"], "2026-11-20T12:00:00Z");
        assert!(sent.get("endedAt").is_none());
        assert!(crate::received::is_valid_experience_record(&sent));
    }

    #[test]
    fn projection_enforces_lexicon_array_and_string_ceilings() {
        let journal = tempfile::tempdir().unwrap();
        let dir = journal.path();
        std::fs::create_dir(dir.join("config")).unwrap();
        std::fs::write(
            dir.join("config/journal.json"),
            r#"{"identity":{"timezone":"UTC"}}"#,
        )
        .unwrap();
        let long_name = "a".repeat(500);
        let people: Vec<Value> = (0..120)
            .map(|i| json!({"type":"Person","entity_id":format!("p{i}"),"name":format!("{long_name}-{i}"),"aliases":[]}))
            .collect();
        let locations: Vec<Value> = (0..25)
            .map(|i| json!(format!("{long_name}-place-{i}")))
            .collect();
        let act = json!({"day":"20261120","stream":"desk","id":"a1"});
        let h: HydratedExperience = serde_json::from_value(json!({
            "id": "exp_ceilings",
            "primary_facet": "life",
            "anchor_day": "20261120",
            "started_at": "2026-11-20T10:00:00Z",
            "ended_at": "2026-11-20T11:00:00Z",
            "locations": locations,
            "moments": [],
            "hydrated": {
                "people": people,
                "media": [],
                "activities": [{
                    "ref": act,
                    "facet": "life",
                    "activity": "walk",
                    "title": "Walk",
                    "description": "",
                    "started_at": "2026-11-20T10:00:00Z",
                    "ended_at": "2026-11-20T11:00:00Z",
                    "seg_count": 1,
                    "duration_min": 60,
                    "has_story": false,
                    "hidden": false,
                    "missing": false,
                    "segment_evidence": []
                }]
            }
        }))
        .unwrap();
        let projected = super::project::<&'static str>(
            dir,
            &h,
            ShareDetailPolicy::OverviewOnly,
            &Mask::default(),
            Timestamp::UNIX_EPOCH,
            Timestamp::UNIX_EPOCH,
            |_| Ok(None),
        )
        .unwrap()
        .unwrap();
        assert!(crate::received::is_valid_experience_record(&projected));
        assert_eq!(projected["people"].as_array().unwrap().len(), 100);
        assert_eq!(projected["locations"].as_array().unwrap().len(), 10);
        assert!(
            projected["people"][0]["name"]
                .as_str()
                .unwrap()
                .chars()
                .count()
                <= 120
        );
        assert!(
            projected["locations"][0]["name"]
                .as_str()
                .unwrap()
                .chars()
                .count()
                <= 200
        );
    }
}
