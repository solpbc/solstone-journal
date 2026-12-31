// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! MCP read projection and strict `AdmittedCategory` enforcement for Experiences
//! served through existing `get_week`, `search`, and `fetch` tools.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{Map, Value, json};
use solstone_core_entity::hidden_participation_entity_ids;
use solstone_core_facets::{
    ActivityRef, ExperienceHydrationContext, ExperienceRecord, HydratedActivity,
    HydratedExperience, drop_unwritten_words, get_experience, hydrate_experience_with,
    list_experiences_in_range,
};
use solstone_core_format::content::parse_jsonl_objects;
use solstone_core_indexer_query::AdmittedCategory;
use solstone_core_journal_io::is_day_key;

use crate::dispatch::{DispatchPrincipal, available_facets, codec};
use crate::permissions::ConnectionReadSnapshot;
use crate::references::{ExperienceReference, ReferenceTarget};

/// Parse `facets/<facet>/experiences/<YYYYMMDD>.jsonl` into `(facet_dir, anchor_day)`.
pub(crate) fn parse_experience_path(path: &str) -> Option<(String, String)> {
    let trimmed = path.strip_prefix("facets/")?;
    let mut parts = trimmed.split('/');
    let facet = parts.next()?;
    if facet.is_empty() || parts.next() != Some("experiences") {
        return None;
    }
    let file = parts.next()?;
    if parts.next().is_some() {
        return None;
    }
    let day = file.strip_suffix(".jsonl")?;
    if !is_day_key(day) {
        return None;
    }
    Some((facet.to_owned(), day.to_owned()))
}

/// Check whether one `media_ref` (`YYYYMMDD/stream/HHMMSS_LEN`) is permitted by
/// the connection's `Photos` / `Screenshots` category grants.
pub(crate) fn media_ref_allowed(media_ref: &str, snapshot: &ConnectionReadSnapshot) -> bool {
    let stream = media_ref.split('/').nth(1).unwrap_or("").to_lowercase();
    if stream.contains("screenshot") {
        snapshot.categories.contains(&AdmittedCategory::Screenshots)
    } else {
        snapshot.categories.contains(&AdmittedCategory::Photos)
    }
}

/// A stored Experience as an agent reads it: not one the owner hid, and without
/// what a delete left for the journal to write again. Take it before hydrating,
/// which looks up the people this leaves out.
fn readable(mut record: ExperienceRecord) -> Option<ExperienceRecord> {
    if record.hidden {
        return None;
    }
    let stored = record.clone();
    drop_unwritten_words(&mut record, &stored);
    Some(record)
}

/// Live-verify an indexed Experience hit at `(path, idx)` against the connection's
/// `Facets` grant, admitted facet scope, and live `hidden: false` state.
pub(crate) fn live_experience_for_indexed_hit(
    journal: &Path,
    snapshot: &ConnectionReadSnapshot,
    path: &str,
    idx: i64,
) -> Option<(ExperienceRecord, String, String, String)> {
    if !snapshot.categories.contains(&AdmittedCategory::Facets) {
        return None;
    }
    let (facet_dir, anchor_day) = parse_experience_path(path)?;
    let facets = available_facets(journal, snapshot).ok()?;
    let (facet_id, _, decl) = facets.into_iter().find(|(_, dir, _)| dir == &facet_dir)?;
    let facet_title = decl
        .as_ref()
        .filter(|d| !d.title.is_empty())
        .map(|d| d.title.clone())
        .unwrap_or_else(|| facet_dir.clone());

    let raw_bytes = crate::activity_admit::read_contained_source(journal, path)?;
    let text = String::from_utf8(raw_bytes).ok()?;
    // The index counts the lines that are records, so a damaged one has no entry.
    let entry = parse_jsonl_objects(&text)
        .into_iter()
        .nth(usize::try_from(idx).ok()?)?;
    // By its id, as one that came from a merged facet is read as this facet's.
    let id = entry.get("id")?.as_str()?;
    let record = get_experience(journal, &facet_dir, &anchor_day, id).ok()??;
    if record.anchor_day != anchor_day {
        return None;
    }
    Some((readable(record)?, facet_id, facet_dir, facet_title))
}

/// Admitted facet directory set for the current read snapshot.
pub(crate) fn admitted_facet_dirs(
    journal: &Path,
    snapshot: &ConnectionReadSnapshot,
) -> BTreeSet<String> {
    available_facets(journal, snapshot)
        .map(|facets| facets.into_iter().map(|(_, dir, _)| dir).collect())
        .unwrap_or_default()
}

/// Live-verify an opaque `ExperienceReference` against the connection's `Facets`
/// grant, admitted facet scope, and live `hidden: false` state.
pub(crate) fn live_experience_for_ref(
    journal: &Path,
    snapshot: &ConnectionReadSnapshot,
    exp_ref: &ExperienceReference,
) -> Option<(ExperienceRecord, String, BTreeSet<String>)> {
    if !snapshot.categories.contains(&AdmittedCategory::Facets) {
        return None;
    }
    let facets = available_facets(journal, snapshot).ok()?;
    let admitted_dirs: BTreeSet<String> = facets.iter().map(|(_, dir, _)| dir.clone()).collect();
    let (_, matched_dir, decl) = facets
        .iter()
        .find(|(id, dir, _)| id == &exp_ref.facet_id || dir == &exp_ref.facet_dir)?;
    let facet_title = decl
        .as_ref()
        .filter(|d| !d.title.is_empty())
        .map(|d| d.title.clone())
        .unwrap_or_else(|| matched_dir.clone());
    let record = get_experience(
        journal,
        matched_dir,
        &exp_ref.anchor_day,
        &exp_ref.experience_id,
    )
    .ok()??;
    Some((readable(record)?, facet_title, admitted_dirs))
}

/// Filter a hydrated Experience payload strictly by every `AdmittedCategory`
/// boundary (`Facets` + admitted facet scope, `Entities` +
/// `hidden_participation_entity_ids`, `Places` + `places_precision`,
/// `Photos` / `Screenshots`). An activity the owner hid is left out with its
/// references, and so are the people, photos and times that only it accounts for.
/// The Experience's own words, places and moments stay: they are its record, and
/// the owner still sees them there.
pub(crate) fn filter_hydrated_experience(
    journal: &Path,
    snapshot: &ConnectionReadSnapshot,
    admitted_facet_dirs: &BTreeSet<String>,
    hydrated: &HydratedExperience,
    facet_title: &str,
    reference: Option<String>,
) -> Value {
    let hidden_entities = hidden_participation_entity_ids(journal);
    filter_hydrated_experience_with(
        snapshot,
        admitted_facet_dirs,
        hydrated,
        facet_title,
        reference,
        &hidden_entities,
    )
}

/// [`filter_hydrated_experience`] against `hidden_participation_entity_ids`
/// already read, so a list of Experiences reads the journal's entities once.
fn filter_hydrated_experience_with(
    snapshot: &ConnectionReadSnapshot,
    admitted_facet_dirs: &BTreeSet<String>,
    hydrated: &HydratedExperience,
    facet_title: &str,
    reference: Option<String>,
    hidden_entities: &BTreeSet<String>,
) -> Value {
    let exp = &hydrated.experience;
    let allow_entities = snapshot.categories.contains(&AdmittedCategory::Entities);
    let places_precision = snapshot
        .categories
        .contains(&AdmittedCategory::Places)
        .then(|| snapshot.places_precision())
        .flatten();

    // The activities this connection may be told of: in a facet it was given, and
    // not hidden by the owner. One that isn't found can't be told from a hidden one.
    let primary = &exp.primary_facet;
    let activities: Vec<&HydratedActivity> = hydrated
        .hydrated
        .activities
        .iter()
        .filter(|act| {
            !act.hidden
                && !act.missing
                && admitted_facet_dirs.contains(act.ref_item.effective_facet(primary))
        })
        .collect();
    // Without the stream, which a reference can leave empty: an id is unique
    // within its facet's day.
    let activity_key = |act: &ActivityRef| {
        let facet = act.effective_facet(primary);
        (act.day.clone(), facet.to_owned(), act.id.clone())
    };
    let activity_keys: BTreeSet<_> = activities
        .iter()
        .map(|act| activity_key(&act.ref_item))
        .collect();
    // By segment and not by stream, which another activity can share.
    let segments: BTreeSet<String> = activities
        .iter()
        .flat_map(|act| &act.segment_evidence)
        .map(|seg| format!("{}/{}/{}", seg.day, seg.stream, seg.segment))
        .collect();
    // Which activity named someone isn't always known. With every activity given,
    // it doesn't matter.
    let all_given = activities.len() == hydrated.hydrated.activities.len();
    let person_given = |id: &str| {
        let sources = hydrated.hydrated.name_sources.get(id);
        let mut sources = sources.into_iter().flatten();
        all_given || sources.any(|act| activity_keys.contains(&activity_key(act)))
    };
    let photos: BTreeSet<&str> = hydrated
        .hydrated
        .media
        .iter()
        .filter(|m| m.live && segments.contains(&m.media_ref))
        .map(|m| m.media_ref.as_str())
        .filter(|media_ref| media_ref_allowed(media_ref, snapshot))
        .collect();
    let (started_at, ended_at) = given_times(exp, &activities);
    let admitted_activities: Vec<Value> = activities
        .iter()
        .map(|act| {
            json!({
                "ref": act.ref_item,
                "facet": act.facet,
                "activity": act.activity,
                "title": act.title,
                "started_at": act.started_at,
                "ended_at": act.ended_at,
                "duration_min": act.duration_min,
                "seg_count": act.seg_count,
                "description": act.description,
                "has_story": act.has_story,
            })
        })
        .collect();

    let moments: Vec<Value> = exp
        .moments
        .iter()
        .map(|m| {
            let filtered_arefs: Vec<_> = m
                .activity_refs
                .iter()
                .filter(|named| activity_keys.contains(&activity_key(named)))
                .collect();
            let filtered_srefs: Vec<_> = m
                .segment_refs
                .iter()
                .filter(|seg| segments.contains(*seg))
                .collect();
            let filtered_mrefs: Vec<String> = m
                .media_refs
                .iter()
                .filter(|mr| photos.contains(mr.as_str()))
                .cloned()
                .collect();
            let mut obj = Map::new();
            obj.insert("id".to_owned(), json!(m.id));
            obj.insert("started_at".to_owned(), json!(m.started_at));
            obj.insert("ended_at".to_owned(), json!(m.ended_at));
            obj.insert("summary".to_owned(), json!(m.summary));
            obj.insert("activity_refs".to_owned(), json!(filtered_arefs));
            obj.insert("segment_refs".to_owned(), json!(filtered_srefs));
            if !filtered_mrefs.is_empty() {
                obj.insert("media_refs".to_owned(), json!(filtered_mrefs));
            }
            Value::Object(obj)
        })
        .collect();

    let mut out = Map::new();
    out.insert("id".to_owned(), json!(exp.id));
    out.insert("title".to_owned(), json!(exp.title));
    out.insert("summary".to_owned(), json!(exp.summary));
    out.insert("facet".to_owned(), json!(facet_title));
    out.insert("primary_facet".to_owned(), json!(exp.primary_facet));
    out.insert("anchor_day".to_owned(), json!(exp.anchor_day));
    out.insert("started_at".to_owned(), json!(started_at));
    out.insert("ended_at".to_owned(), json!(ended_at));
    out.insert("membership_source".to_owned(), json!(exp.membership_source));
    out.insert(
        "content_kind".to_owned(),
        json!(AdmittedCategory::Facets.as_str()),
    );
    out.insert("moments".to_owned(), Value::Array(moments));
    out.insert("activities".to_owned(), Value::Array(admitted_activities));

    if allow_entities {
        let people: Vec<Value> = hydrated
            .hydrated
            .people
            .iter()
            .filter(|p| !hidden_entities.contains(&p.entity_id) && person_given(&p.entity_id))
            .map(|p| {
                json!({
                    "entity_id": p.entity_id,
                    "name": p.name,
                    "type": p.entity_type,
                })
            })
            .collect();
        if !people.is_empty() {
            out.insert("people".to_owned(), Value::Array(people));
        }
    }

    if let Some(precision) = places_precision
        && !exp.locations.is_empty()
    {
        out.insert("locations".to_owned(), json!(exp.locations));
        out.insert("places_precision".to_owned(), json!(precision.wire_value()));
    }

    let allowed_media: Vec<Value> = hydrated
        .hydrated
        .media
        .iter()
        .filter(|m| photos.contains(m.media_ref.as_str()))
        .map(|m| json!(m))
        .collect();
    if !allowed_media.is_empty() {
        out.insert("media".to_owned(), Value::Array(allowed_media));
    }

    if let Some(reference) = reference {
        out.insert("reference".to_owned(), json!(reference));
    }

    Value::Object(out)
}

/// When the activities and moments an agent is given began and ended, written as
/// the store writes an activity's times: `2026-03-04T18:10:00`, local. With no time
/// among them, the start is midnight on the Experience's day and there is no end:
/// the stored times would tell when something it isn't given was.
fn given_times(exp: &ExperienceRecord, activities: &[&HydratedActivity]) -> (String, String) {
    let activities = activities
        .iter()
        .map(|act| (&act.started_at, &act.ended_at));
    let moments = exp.moments.iter().map(|m| (&m.started_at, &m.ended_at));
    let (starts, ends): (Vec<_>, Vec<_>) = activities
        .chain(moments)
        .map(|(start, end)| (local_minute(start), local_minute(end)))
        .unzip();
    let start = starts.into_iter().flatten().min().or_else(|| {
        let day = solstone_core_time::parse_day(&exp.anchor_day)?;
        Some(day.at(0, 0, 0, 0))
    });
    let end = ends.into_iter().flatten().max();
    let written = |time: Option<jiff::civil::DateTime>| {
        time.map_or_else(String::new, |time| {
            time.strftime("%Y-%m-%dT%H:%M:%S").to_string()
        })
    };
    (written(start), written(end))
}

/// A stored local time to the minute. A moment's is `2026-03-04 18:10`, which as
/// text comes before any activity's of that day.
fn local_minute(value: &str) -> Option<jiff::civil::DateTime> {
    let minute = value.trim().get(..16)?.replace(' ', "T");
    format!("{minute}:00").parse().ok()
}

/// Collect hydrated, category-filtered non-hidden Experiences for a week or day range.
pub(crate) fn collect_range_experiences(
    journal: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    facets: &[(String, String, String)],
    start_day: &str,
    end_day: &str,
) -> Vec<Value> {
    if !snapshot.categories.contains(&AdmittedCategory::Facets) {
        return Vec::new();
    }
    let admitted_dirs: BTreeSet<String> = facets.iter().map(|(_, dir, _)| dir.clone()).collect();
    let mut rows: Vec<(ExperienceRecord, String, String, String)> = Vec::new();
    for (facet_id, facet_dir, facet_title) in facets {
        let Ok(list) = list_experiences_in_range(journal, facet_dir, start_day, end_day, false)
        else {
            continue;
        };
        for rec in list.into_iter().filter_map(readable) {
            rows.push((
                rec,
                facet_id.clone(),
                facet_dir.clone(),
                facet_title.clone(),
            ));
        }
    }

    if rows.is_empty() {
        return Vec::new();
    }
    // Read the journal's entities once for the whole list, not per Experience.
    let context = ExperienceHydrationContext::load(journal);
    let mut out = Vec::with_capacity(rows.len());
    for (rec, facet_id, facet_dir, facet_title) in rows {
        let reference = codec()
            .mint(
                principal.connection,
                snapshot.generation,
                ReferenceTarget::Experience(ExperienceReference {
                    facet_id,
                    facet_dir,
                    anchor_day: rec.anchor_day.clone(),
                    experience_id: rec.id.clone(),
                }),
            )
            .ok();
        let hydrated = hydrate_experience_with(journal, rec, None, &context);
        out.push(filter_hydrated_experience_with(
            snapshot,
            &admitted_dirs,
            &hydrated,
            &facet_title,
            reference,
            context.hidden_ids(),
        ));
    }
    // By the times given. The stored ones would tell of what isn't.
    out.sort_by_cached_key(|row| {
        ["started_at", "id"].map(|field| row[field].as_str().unwrap_or_default().to_owned())
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use solstone_core_facets::{
        ComposedExperienceUpdate, ExperienceMoment, append_activity_record,
        apply_composed_experience, create_facet, create_owner_experience, set_experience_hidden,
    };
    use solstone_core_format::content::kinds::PlacesPrecision;
    use solstone_core_indexer_query::ConnectionScope;
    use tempfile::TempDir;

    fn snapshot_with(
        categories: &[AdmittedCategory],
        places_precision: Option<PlacesPrecision>,
        scope: ConnectionScope,
    ) -> ConnectionReadSnapshot {
        ConnectionReadSnapshot {
            generation: 1,
            categories: categories.iter().copied().collect(),
            scope,
            places_precision,
        }
    }

    fn seed_person(root: &Path, id: &str, name: &str, hidden: bool) {
        let dir = root.join("entities").join(id);
        std::fs::create_dir_all(&dir).unwrap();
        let mut obj = Map::new();
        obj.insert("id".to_owned(), json!(id));
        obj.insert("name".to_owned(), json!(name));
        obj.insert("type".to_owned(), json!("Person"));
        if hidden {
            obj.insert("blocked".to_owned(), json!(true));
        }
        std::fs::write(dir.join("entity.json"), Value::Object(obj).to_string()).unwrap();
    }

    /// A photo and a screenshot, by stream and segment.
    const PICTURES: [(&str, &str); 2] = [
        ("import.image", "180500_0"),
        ("ios_screenshots", "180600_0"),
    ];

    fn held_by((stream, segment): (&str, &str)) -> ActivityRef {
        ActivityRef {
            day: "20260304".to_owned(),
            stream: stream.to_owned(),
            id: segment.to_owned(),
            facet: None,
        }
    }

    #[test]
    fn admitted_category_and_hidden_boundaries_are_enforced_strictly() {
        let dir = TempDir::new().unwrap();
        create_facet(
            dir.path(),
            "personal",
            "Personal",
            "",
            "#6366f1",
            "✨",
            None,
        )
        .unwrap();
        create_facet(dir.path(), "work", "Work", "", "#0ea5e9", "💼", None).unwrap();
        seed_person(dir.path(), "maya", "Maya Lin", false);
        seed_person(dir.path(), "secret_person", "Hidden Guest", true);

        let mut act1 = Map::new();
        act1.insert("id".to_owned(), json!("social_180000_600"));
        act1.insert("stream".to_owned(), json!("watch"));
        act1.insert("activity".to_owned(), json!("social"));
        act1.insert("description".to_owned(), json!("Dinner with Maya"));
        act1.insert("segments".to_owned(), json!(["180000_600"]));
        act1.insert(
            "participation".to_owned(),
            json!([{"entity_id": "maya", "name": "Maya Lin", "role": "attendee", "source": "voice"}]),
        );
        let _ = append_activity_record(dir.path(), "personal", "20260304", act1).unwrap();
        for (stream, segment) in PICTURES {
            seed_held(dir.path(), "personal", stream, segment, &[segment], &[]);
            seed_picture(dir.path(), stream, segment);
        }

        let mut act_work = Map::new();
        act_work.insert("id".to_owned(), json!("meeting_183000_300"));
        act_work.insert("stream".to_owned(), json!("watch"));
        act_work.insert("activity".to_owned(), json!("meeting"));
        act_work.insert("description".to_owned(), json!("Work call"));
        act_work.insert("segments".to_owned(), json!(["183000_300"]));
        let _ = append_activity_record(dir.path(), "work", "20260304", act_work).unwrap();

        let created = create_owner_experience(
            dir.path(),
            "personal",
            vec![
                ActivityRef {
                    day: "20260304".to_owned(),
                    stream: "watch".to_owned(),
                    id: "social_180000_600".to_owned(),
                    facet: None,
                },
                ActivityRef {
                    day: "20260304".to_owned(),
                    stream: "watch".to_owned(),
                    id: "meeting_183000_300".to_owned(),
                    facet: Some("work".to_owned()),
                },
                held_by(PICTURES[0]),
                held_by(PICTURES[1]),
            ],
            Some("Dinner".to_owned()),
            Some("Alex met Maya.".to_owned()),
            "owner",
            "2026-03-04T20:00:00Z",
        )
        .unwrap();

        let composed = apply_composed_experience(
            dir.path(),
            &solstone_core_facets::get_experience(dir.path(), "personal", "20260304", &created.id)
                .unwrap()
                .unwrap(),
            ComposedExperienceUpdate {
                title: "Dinner at Riverside".to_owned(),
                summary: "Alex had dinner with Maya at Riverside Cafe.".to_owned(),
                locations: vec!["Riverside Cafe".to_owned()],
                entity_refs: vec!["maya".to_owned(), "secret_person".to_owned()],
                moments: vec![ExperienceMoment {
                    id: "m1".to_owned(),
                    started_at: "2026-03-04 18:00".to_owned(),
                    ended_at: "2026-03-04 18:10".to_owned(),
                    summary: "Alex arrived and shared photos.".to_owned(),
                    activity_refs: vec![
                        ActivityRef {
                            day: "20260304".to_owned(),
                            stream: "watch".to_owned(),
                            id: "social_180000_600".to_owned(),
                            facet: None,
                        },
                        ActivityRef {
                            day: "20260304".to_owned(),
                            stream: "watch".to_owned(),
                            id: "meeting_183000_300".to_owned(),
                            facet: Some("work".to_owned()),
                        },
                    ],
                    segment_refs: vec!["20260304/watch/180000_600".to_owned()],
                    media_refs: vec![
                        "20260304/import.image/180500_0".to_owned(),
                        "20260304/ios_screenshots/180600_0".to_owned(),
                    ],
                }],
                started_at: None,
                ended_at: None,
            },
            "2026-03-04T20:05:00Z",
        )
        .unwrap()
        .unwrap();

        let principal = DispatchPrincipal {
            connection: "bearer:test",
            agent_identity: "test-agent",
        };
        let personal_id =
            solstone_core_facets::observe_facet_write_identity(dir.path(), "personal").unwrap();
        let facets_only = vec![(
            personal_id.clone(),
            "personal".to_owned(),
            "Personal".to_owned(),
        )];

        // 1. Without AdmittedCategory::Facets -> zero experiences returned.
        let no_facets = snapshot_with(
            &[AdmittedCategory::Entities],
            None,
            ConnectionScope::WholeJournal,
        );
        assert!(
            collect_range_experiences(
                dir.path(),
                principal,
                &no_facets,
                &facets_only,
                "20260301",
                "20260307"
            )
            .is_empty()
        );

        // 2. With Facets only (no Entities, no Places, no Photos, no Screenshots),
        //    and only `personal` admitted (not `work`).
        let facets_snap = snapshot_with(
            &[AdmittedCategory::Facets],
            None,
            ConnectionScope::WholeJournal,
        );
        let list = collect_range_experiences(
            dir.path(),
            principal,
            &facets_snap,
            &facets_only,
            "20260301",
            "20260307",
        );
        assert_eq!(list.len(), 1);
        let row = &list[0];
        assert!(
            row.get("people").is_none(),
            "Entities withheld must omit people"
        );
        assert!(
            row.get("locations").is_none(),
            "Places withheld must omit locations"
        );
        assert!(
            row["moments"][0].get("media_refs").is_none(),
            "Photos/Screenshots withheld must omit media_refs"
        );
        // Cross-facet `work` activity must be stripped when only `personal` is admitted!
        let given = row["activities"].as_array().unwrap().iter();
        let given: BTreeSet<_> = given
            .map(|act| act["ref"]["id"].as_str().unwrap())
            .collect();
        assert_eq!(
            given,
            BTreeSet::from(["social_180000_600", "180500_0", "180600_0"])
        );

        // 3. With Entities + Places (NamesOnly) + Photos (NO Screenshots):
        let rich_snap = snapshot_with(
            &[
                AdmittedCategory::Facets,
                AdmittedCategory::Entities,
                AdmittedCategory::Places,
                AdmittedCategory::Photos,
            ],
            Some(PlacesPrecision::NamesOnly),
            ConnectionScope::WholeJournal,
        );
        let rich_list = collect_range_experiences(
            dir.path(),
            principal,
            &rich_snap,
            &facets_only,
            "20260301",
            "20260307",
        );
        let rich = &rich_list[0];
        // Only non-hidden Maya appears; hidden `secret_person` is excluded!
        let people = rich["people"].as_array().unwrap();
        assert_eq!(people.len(), 1);
        assert_eq!(people[0]["entity_id"], "maya");
        // Locations appear with places_precision!
        assert_eq!(rich["locations"], json!(["Riverside Cafe"]));
        assert_eq!(rich["places_precision"], json!("names"));
        // Only photo media_ref survives; screenshot media_ref is filtered out!
        assert_eq!(
            rich["moments"][0]["media_refs"],
            json!(["20260304/import.image/180500_0"])
        );

        // 4. Mute (`hidden: true`) immediately removes Experience from range AND live ref lookup!
        set_experience_hidden(
            dir.path(),
            "personal",
            "20260304",
            &composed.id,
            true,
            "owner",
            None,
            "2026-03-04T21:00:00Z",
        )
        .unwrap();
        assert!(
            collect_range_experiences(
                dir.path(),
                principal,
                &rich_snap,
                &facets_only,
                "20260301",
                "20260307"
            )
            .is_empty()
        );
        assert!(
            live_experience_for_ref(
                dir.path(),
                &rich_snap,
                &ExperienceReference {
                    facet_id: personal_id,
                    facet_dir: "personal".to_owned(),
                    anchor_day: "20260304".to_owned(),
                    experience_id: composed.id,
                }
            )
            .is_none()
        );
    }

    const DINNER: &str = "social_180000_600";
    const CLINIC: &str = "visit_183000_300";

    fn on_watch(id: &str) -> ActivityRef {
        ActivityRef {
            day: "20260304".to_owned(),
            stream: "watch".to_owned(),
            id: id.to_owned(),
            facet: None,
        }
    }

    /// An Experience of two activities on one day and one stream, "Dinner" in
    /// Personal and "Clinic" in `clinic_facet`. Both hold the segment at 18:10.
    fn dinner_and_clinic(clinic_facet: &str) -> (TempDir, String) {
        let dir = TempDir::new().unwrap();
        let root = dir.path();
        for (name, title) in [("personal", "Personal"), ("health", "Health")] {
            create_facet(root, name, title, "", "#6366f1", "✨", None).unwrap();
        }
        for (facet, id, title, segments) in [
            ("personal", DINNER, "Dinner", ["180000_600", "181000_300"]),
            (clinic_facet, CLINIC, "Clinic", ["181000_300", "183000_300"]),
        ] {
            let mut act = Map::new();
            act.insert("id".to_owned(), json!(id));
            act.insert("stream".to_owned(), json!("watch"));
            act.insert("activity".to_owned(), json!("social"));
            act.insert("title".to_owned(), json!(title));
            act.insert("description".to_owned(), json!(format!("{title} words")));
            act.insert("segments".to_owned(), json!(segments));
            let _ = append_activity_record(root, facet, "20260304", act).unwrap();
        }
        let mut clinic = on_watch(CLINIC);
        clinic.facet = (clinic_facet != "personal").then(|| clinic_facet.to_owned());
        let both = vec![on_watch(DINNER), clinic];
        let created = create_owner_experience(
            root,
            "personal",
            both.clone(),
            Some("An evening".to_owned()),
            Some("Alex was out.".to_owned()),
            "owner",
            "2026-03-04T20:00:00Z",
        )
        .unwrap();
        apply_composed_experience(
            root,
            &created,
            ComposedExperienceUpdate {
                title: "An evening".to_owned(),
                summary: "Alex was out.".to_owned(),
                locations: Vec::new(),
                entity_refs: Vec::new(),
                moments: vec![ExperienceMoment {
                    id: "m1".to_owned(),
                    started_at: "2026-03-04 18:00".to_owned(),
                    ended_at: "2026-03-04 18:35".to_owned(),
                    summary: "Alex went from one to the other.".to_owned(),
                    activity_refs: both,
                    segment_refs: ["180000_600", "181000_300", "183000_300"]
                        .map(|segment| format!("20260304/watch/{segment}"))
                        .to_vec(),
                    media_refs: Vec::new(),
                }],
                started_at: None,
                ended_at: None,
            },
            "2026-03-04T20:05:00Z",
        )
        .unwrap()
        .unwrap();
        (dir, created.id)
    }

    fn hide_the_clinic(root: &Path, hidden: bool) {
        solstone_core_facets::set_activity_hidden(
            root,
            "personal",
            "20260304",
            CLINIC,
            hidden,
            "owner",
            None,
            "2026-03-04T21:00:00Z",
        )
        .unwrap()
        .unwrap();
    }

    fn personal_only(root: &Path) -> (ConnectionReadSnapshot, String) {
        let id = solstone_core_facets::observe_facet_write_identity(root, "personal").unwrap();
        let scope = ConnectionScope::ChosenFacets {
            ids: BTreeSet::from([id.clone()]),
        };
        (snapshot_with(&[AdmittedCategory::Facets], None, scope), id)
    }

    /// The Experience as an agent given Personal gets it with the others of its days.
    fn in_a_range(root: &Path) -> Value {
        let (snapshot, id) = personal_only(root);
        let principal = DispatchPrincipal {
            connection: "bearer:test",
            agent_identity: "test-agent",
        };
        let facets = [(id, "personal".to_owned(), "Personal".to_owned())];
        let mut found =
            collect_range_experiences(root, principal, &snapshot, &facets, "20260301", "20260307");
        assert_eq!(found.len(), 1);
        let mut experience = found.remove(0);
        // A new one each time.
        let reference = experience.as_object_mut().unwrap().remove("reference");
        assert!(reference.is_some());
        experience
    }

    /// The same, asked for by its own reference.
    fn by_reference(root: &Path, id: &str) -> Value {
        let (snapshot, facet_id) = personal_only(root);
        let reference = ExperienceReference {
            facet_id,
            facet_dir: "personal".to_owned(),
            anchor_day: "20260304".to_owned(),
            experience_id: id.to_owned(),
        };
        let (record, title, facets) = live_experience_for_ref(root, &snapshot, &reference).unwrap();
        let hydrated = solstone_core_facets::hydrate_experience(root, record, None);
        filter_hydrated_experience(root, &snapshot, &facets, &hydrated, &title, None)
    }

    /// `titles` by the activities it lists, `refs` and `segments` by its moment.
    fn assert_tells(experience: &Value, titles: &[&str], refs: &[&str], segments: &[&str]) {
        let each = |list: &Value, field: &str| -> Vec<Value> {
            let list = list.as_array().unwrap().iter();
            list.map(|item| item[field].clone()).collect()
        };
        let moment = &experience["moments"][0];
        assert_eq!(each(&experience["activities"], "title"), titles);
        assert_eq!(each(&moment["activity_refs"], "id"), refs);
        let segments: Vec<_> = segments
            .iter()
            .map(|segment| format!("20260304/watch/{segment}"))
            .collect();
        assert_eq!(moment["segment_refs"], json!(segments));
        // Its own words are its record, whatever became of an activity.
        assert_eq!(experience["title"], "An evening");
        assert_eq!(experience["summary"], "Alex was out.");
        assert_eq!(moment["summary"], "Alex went from one to the other.");
        assert_eq!(moment["ended_at"], "2026-03-04 18:35");
    }

    /// Hidden, then shown again. The dinner is there whole both times.
    fn assert_a_hidden_activity_stays_out(read: impl Fn(&Path, &str) -> Value) {
        let (dir, id) = dinner_and_clinic("personal");
        let root = dir.path();
        let whole = read(root, &id);
        let all = ["180000_600", "181000_300", "183000_300"];
        assert_tells(&whole, &["Dinner", "Clinic"], &[DINNER, CLINIC], &all);

        hide_the_clinic(root, true);
        let day = root.join("facets/personal/activities/20260304.jsonl");
        let original = std::fs::read(&day).unwrap();
        std::fs::write(&day, [b"\xff\n".as_slice(), &original].concat()).unwrap();
        let hidden = read(root, &id);
        std::fs::write(day, original).unwrap();
        assert_tells(&hidden, &["Dinner"], &[DINNER], &all[..2]);
        assert_eq!(hidden["activities"][0], whole["activities"][0]);
        assert_eq!(whole["activities"][0]["description"], "Dinner words");
        assert_eq!(whole["activities"][0]["seg_count"], 2);
        let text = hidden.to_string();
        for of_the_clinic in ["Clinic", CLINIC, "183000_300"] {
            assert!(!text.contains(of_the_clinic), "{of_the_clinic}: {text}");
        }

        hide_the_clinic(root, false);
        assert_eq!(read(root, &id), whole);
    }

    #[test]
    fn a_range_of_experiences_leaves_out_an_activity_the_owner_hid() {
        assert_a_hidden_activity_stays_out(|root, _| in_a_range(root));
    }

    #[test]
    fn an_experience_by_reference_leaves_out_an_activity_the_owner_hid() {
        assert_a_hidden_activity_stays_out(by_reference);
    }

    /// Whether the owner hid it can't be told then.
    #[test]
    fn an_experience_has_no_reference_to_an_activity_that_cant_be_read() {
        let (dir, id) = dinner_and_clinic("personal");
        let day = dir.path().join("facets/personal/activities/20260304.jsonl");
        std::fs::write(day, b"\xff\n").unwrap();
        for experience in [in_a_range(dir.path()), by_reference(dir.path(), &id)] {
            assert_tells(&experience, &[], &[], &[]);
        }
    }

    #[test]
    fn a_moment_kept_while_an_activity_cant_be_read_has_no_reference_to_it() {
        let (dir, id) = dinner_and_clinic("personal");
        let root = dir.path();
        let day = root.join("facets/personal/activities/20260304.jsonl");
        let whole = std::fs::read_to_string(&day).unwrap();
        let dinner = whole.lines().find(|line| line.contains(DINNER)).unwrap();
        std::fs::write(&day, format!("{dinner}\n{{\"id\":\"{CLINIC}\n")).unwrap();
        let row = solstone_core_facets::get_experience(root, "personal", "20260304", &id)
            .unwrap()
            .unwrap();
        let untold = solstone_core_facets::experience_composition_inputs(root, &row)
            .unwrap()
            .rewrite;
        let words = ComposedExperienceUpdate {
            title: row.title.clone(),
            summary: row.summary.clone(),
            locations: Vec::new(),
            entity_refs: Vec::new(),
            moments: Vec::new(),
            started_at: None,
            ended_at: None,
        };
        let at = "2026-03-04T22:00:00Z";
        solstone_core_facets::apply_partly_composed_experience(root, &row, &untold, words, at)
            .unwrap()
            .unwrap();
        for experience in [in_a_range(root), by_reference(root, &id)] {
            let segments = ["180000_600", "181000_300"];
            assert_tells(&experience, &["Dinner"], &[DINNER], &segments);
        }
    }

    #[test]
    fn a_shared_stream_doesnt_let_through_the_segments_of_a_facet_not_given() {
        let (dir, id) = dinner_and_clinic("health");
        for experience in [in_a_range(dir.path()), by_reference(dir.path(), &id)] {
            let segments = ["180000_600", "181000_300"];
            assert_tells(&experience, &["Dinner"], &[DINNER], &segments);
        }
    }

    /// One Experience row as the store writes it, over the activities at `segments`.
    fn row(id: &str, title: &str, segments: &[&str]) -> Value {
        let refs: Vec<Value> = segments
            .iter()
            .map(|seg| json!({"day": "20260304", "stream": "watch", "id": format!("social_{seg}")}))
            .collect();
        json!({
            "id": id, "primary_facet": "personal", "anchor_day": "20260304",
            "started_at": "2026-03-04 18:00", "ended_at": "2026-03-04 18:10",
            "title": title, "summary": "Alex was out.", "activities": refs,
            "revision": 1, "composed_at": "2026-03-04T20:05:00Z",
        })
    }

    fn write_rows(root: &Path, facet: &str, lines: &[String]) {
        let day = root.join(format!("facets/{facet}/experiences/20260304.jsonl"));
        std::fs::create_dir_all(day.parent().unwrap()).unwrap();
        std::fs::write(day, lines.concat()).unwrap();
    }

    /// An activity at `segment`, with `people` who took part.
    fn seed_activity(root: &Path, segment: &str, people: &[(&str, &str)]) {
        let id = format!("social_{segment}");
        seed_held(root, "personal", "watch", &id, &[segment], people);
    }

    fn seed_held(
        root: &Path,
        facet: &str,
        stream: &str,
        id: &str,
        segments: &[&str],
        people: &[(&str, &str)],
    ) {
        let mut act = Map::new();
        act.insert("id".to_owned(), json!(id));
        act.insert("stream".to_owned(), json!(stream));
        act.insert("activity".to_owned(), json!("meeting"));
        act.insert("title".to_owned(), json!(format!("At {}", segments[0])));
        let names: Vec<&str> = people.iter().map(|(_, name)| *name).collect();
        act.insert(
            "description".to_owned(),
            json!(format!("With {}", names.join(" and "))),
        );
        act.insert("segments".to_owned(), json!(segments));
        let part = |(id, name): &(&str, &str)| json!({"entity_id": id, "name": name, "role": "attendee", "source": "voice"});
        act.insert(
            "participation".to_owned(),
            json!(people.iter().map(part).collect::<Vec<_>>()),
        );
        let _ = append_activity_record(root, facet, "20260304", act).unwrap();
    }

    fn seed_picture(root: &Path, stream: &str, segment: &str) {
        let at = root.join("chronicle/20260304").join(stream).join(segment);
        std::fs::create_dir_all(&at).unwrap();
        std::fs::write(at.join("original.jpg"), b"jpeg").unwrap();
    }

    fn hide(root: &Path, id: &str) {
        solstone_core_facets::set_activity_hidden(
            root,
            "personal",
            "20260304",
            id,
            true,
            "owner",
            None,
            "2026-03-04T21:00:00Z",
        )
        .unwrap()
        .unwrap();
    }

    /// Places are only ever given with the whole journal.
    fn personal_with(
        root: &Path,
        categories: &[AdmittedCategory],
    ) -> (ConnectionReadSnapshot, String) {
        let id = solstone_core_facets::observe_facet_write_identity(root, "personal").unwrap();
        if categories.contains(&AdmittedCategory::Places) {
            let precision = Some(PlacesPrecision::NamesOnly);
            let scope = ConnectionScope::WholeJournal;
            return (snapshot_with(categories, precision, scope), id);
        }
        let scope = ConnectionScope::ChosenFacets {
            ids: BTreeSet::from([id.clone()]),
        };
        (snapshot_with(categories, None, scope), id)
    }

    /// The week's Experiences, for a connection given Personal and `categories`.
    fn week(root: &Path, categories: &[AdmittedCategory]) -> Vec<Value> {
        let (snapshot, id) = personal_with(root, categories);
        let principal = DispatchPrincipal {
            connection: "bearer:test",
            agent_identity: "test-agent",
        };
        let facets = [(id, "personal".to_owned(), "Personal".to_owned())];
        collect_range_experiences(root, principal, &snapshot, &facets, "20260301", "20260307")
    }

    /// The day's one Experience each way it is read: in a week, from a search hit
    /// and by its own reference.
    fn each_way(root: &Path, categories: &[AdmittedCategory]) -> [Value; 3] {
        let mut listed = week(root, categories);
        assert_eq!(listed.len(), 1);
        let mut listed = listed.remove(0);
        listed.as_object_mut().unwrap().remove("reference");
        let (snapshot, facet_id) = personal_with(root, categories);
        let dirs = admitted_facet_dirs(root, &snapshot);
        let read = |record: ExperienceRecord, title: &str| {
            let hydrated = solstone_core_facets::hydrate_experience(root, record, None);
            filter_hydrated_experience(root, &snapshot, &dirs, &hydrated, title, None)
        };
        let path = "facets/personal/experiences/20260304.jsonl";
        let (found, _, _, title) =
            live_experience_for_indexed_hit(root, &snapshot, path, 0).unwrap();
        let hit = read(found, &title);
        let reference = ExperienceReference {
            facet_id,
            facet_dir: "personal".to_owned(),
            anchor_day: "20260304".to_owned(),
            experience_id: listed["id"].as_str().unwrap().to_owned(),
        };
        let (record, title, _) = live_experience_for_ref(root, &snapshot, &reference).unwrap();
        [listed, hit, read(record, &title)]
    }

    /// `field` of each item in `experience`'s `list`, which may be left out.
    fn each<'a>(experience: &'a Value, list: &str, field: &str) -> Vec<&'a str> {
        let items = experience[list].as_array().into_iter().flatten();
        items.map(|item| item[field].as_str().unwrap()).collect()
    }

    fn personal() -> TempDir {
        let dir = TempDir::new().unwrap();
        for (name, title) in [("personal", "Personal"), ("health", "Health")] {
            create_facet(dir.path(), name, title, "", "#6366f1", "✨", None).unwrap();
        }
        dir
    }

    fn assert_pictures(root: &Path, segments: &[&str]) {
        let named: Vec<_> = segments
            .iter()
            .map(|segment| format!("20260304/import.image/{segment}"))
            .collect();
        for experience in each_way(root, &[AdmittedCategory::Facets, AdmittedCategory::Photos]) {
            assert_eq!(each(&experience, "media", "media_ref"), named);
            let moment = &experience["moments"][0];
            assert_eq!(moment["media_refs"], json!(named));
        }
    }

    #[test]
    fn a_photo_that_was_deleted_or_is_private_isnt_named() {
        let dir = personal();
        let root = dir.path();
        // The last one's folder went to the trash.
        let pictures = [
            ("import.image", "180500_0"),
            ("photos", "180600_0"),
            ("import.image", "180700_0"),
        ];
        let mut dinner = row("exp_dinner", "Dinner", &[]);
        for (stream, segment) in pictures {
            seed_held(root, "personal", stream, segment, &[segment], &[]);
            seed_picture(root, stream, segment);
        }
        dinner["activities"] = json!(pictures.map(held_by));
        dinner["moments"] = json!([{
            "id": "m1", "started_at": "2026-03-04 18:00", "ended_at": "2026-03-04 18:10",
            "summary": "Alex took photos.", "activity_refs": [], "segment_refs": [],
            "media_refs": pictures.map(|(stream, segment)| format!("20260304/{stream}/{segment}")),
        }]);
        write_rows(root, "personal", &[format!("{dinner}\n")]);
        std::fs::write(
            root.join("chronicle/20260304/photos/180600_0/library_photo_result.json"),
            r#"{"status":"private"}"#,
        )
        .unwrap();
        std::fs::remove_dir_all(root.join("chronicle/20260304/import.image/180700_0")).unwrap();
        assert_pictures(root, &["180500_0"]);
    }

    #[test]
    fn a_photo_goes_with_an_activity_that_is_given() {
        let dir = personal();
        let root = dir.path();
        for segment in ["180500_0", "180800_0", "180900_0"] {
            seed_picture(root, "import.image", segment);
        }
        // The first picture is in both of Personal's activities.
        for (facet, id, segments) in [
            ("personal", "dinner", &["180500_0"][..]),
            ("personal", "clinic", &["180500_0", "180800_0"][..]),
            ("health", "checkup", &["180900_0"][..]),
        ] {
            seed_held(root, facet, "import.image", id, segments, &[]);
        }
        let mut evening = row("exp_evening", "Evening", &[]);
        evening["activities"] = json!([
            {"day": "20260304", "stream": "import.image", "id": "dinner"},
            {"day": "20260304", "stream": "import.image", "id": "clinic"},
            {"day": "20260304", "stream": "import.image", "id": "checkup", "facet": "health"},
        ]);
        evening["moments"] = json!([{
            "id": "m1", "started_at": "2026-03-04 18:00", "ended_at": "2026-03-04 18:10",
            "summary": "Alex took photos.", "activity_refs": [], "segment_refs": [],
            "media_refs": [
                "20260304/import.image/180500_0",
                "20260304/import.image/180800_0",
                "20260304/import.image/180900_0",
            ],
        }]);
        write_rows(root, "personal", &[format!("{evening}\n")]);
        assert_pictures(root, &["180500_0", "180800_0"]);
        hide(root, "clinic");
        assert_pictures(root, &["180500_0"]);
    }

    #[test]
    fn a_person_is_listed_for_an_activity_that_is_given() {
        const MAYA: (&str, &str) = ("maya", "Maya Lin");
        const NOOR: (&str, &str) = ("noor", "Noor Haddad");
        let categories = [AdmittedCategory::Facets, AdmittedCategory::Entities];
        // The clinic in the same facet, then in one that isn't given.
        for facet in ["personal", "health"] {
            let dir = personal();
            let root = dir.path();
            for (id, name) in [MAYA, NOOR, ("ravi", "Ravi Sen")] {
                seed_person(root, id, name, false);
            }
            seed_activity(root, "180000_600", &[MAYA]);
            seed_held(
                root,
                facet,
                "watch",
                "clinic",
                &["183000_300"],
                &[MAYA, NOOR],
            );
            let mut evening = row("exp_evening", "Evening", &["180000_600"]);
            let clinic =
                json!({"day": "20260304", "stream": "watch", "id": "clinic", "facet": facet});
            evening["activities"].as_array_mut().unwrap().push(clinic);
            // Neither activity says Ravi was there, so which one it was from isn't known.
            evening["entity_refs"] = json!(["maya", "noor", "ravi"]);
            write_rows(root, "personal", &[format!("{evening}\n")]);
            if facet == "personal" {
                for experience in each_way(root, &categories) {
                    let people = each(&experience, "people", "entity_id");
                    assert_eq!(people, ["maya", "noor", "ravi"]);
                }
                hide(root, "clinic");
            }
            for experience in each_way(root, &categories) {
                let people = each(&experience, "people", "entity_id");
                assert_eq!(people, ["maya"], "the clinic in {facet}");
            }
        }
    }

    fn assert_times(root: &Path, started_at: &str, ended_at: &str) {
        for experience in each_way(root, &[AdmittedCategory::Facets]) {
            let times = (&experience["started_at"], &experience["ended_at"]);
            assert_eq!(times, (&json!(started_at), &json!(ended_at)));
        }
    }

    /// Dinner from 18:00 to 18:10, and the clinic from 17:00 to 19:00 in `facet`.
    /// The stored times are those of both.
    fn dinner_after_the_clinic(root: &Path, facet: &str, moments: Value) {
        seed_activity(root, "180000_600", &[]);
        seed_held(root, facet, "watch", "clinic", &["170000_7200"], &[]);
        let mut evening = row("exp_evening", "Evening", &["180000_600"]);
        let clinic = json!({"day": "20260304", "stream": "watch", "id": "clinic", "facet": facet});
        evening["activities"].as_array_mut().unwrap().push(clinic);
        evening["started_at"] = json!("2026-03-04T17:00:00");
        evening["ended_at"] = json!("2026-03-04T19:00:00");
        evening["moments"] = moments;
        write_rows(root, "personal", &[format!("{evening}\n")]);
    }

    #[test]
    fn the_times_of_an_experience_are_those_of_the_activities_that_are_given() {
        let dir = personal();
        let root = dir.path();
        dinner_after_the_clinic(root, "personal", json!([]));
        assert_times(root, "2026-03-04T17:00:00", "2026-03-04T19:00:00");
        hide(root, "clinic");
        assert_times(root, "2026-03-04T18:00:00", "2026-03-04T18:10:00");

        let dir = personal();
        dinner_after_the_clinic(dir.path(), "health", json!([]));
        assert_times(dir.path(), "2026-03-04T18:00:00", "2026-03-04T18:10:00");
    }

    /// A moment's times are written another way, which as text comes before any
    /// activity's.
    #[test]
    fn the_times_of_an_experience_take_in_its_moments() {
        let dir = personal();
        let root = dir.path();
        let moments = json!([{
            "id": "m1", "started_at": "2026-03-04 18:05", "ended_at": "2026-03-04 18:40",
            "summary": "Alex walked home.",
        }]);
        dinner_after_the_clinic(root, "personal", moments);
        hide(root, "clinic");
        assert_times(root, "2026-03-04T18:00:00", "2026-03-04T18:40:00");
    }

    #[test]
    fn an_experience_with_nothing_given_that_has_a_time_starts_at_midnight() {
        let dir = personal();
        let root = dir.path();
        dinner_after_the_clinic(root, "personal", json!([]));
        hide(root, "clinic");
        hide(root, "social_180000_600");
        assert_times(root, "2026-03-04T00:00:00", "");
    }

    /// By the times the agent is sent: the stored ones would tell that something
    /// it isn't given came first.
    #[test]
    fn a_week_lists_its_experiences_by_the_times_it_gives() {
        let dir = personal();
        let root = dir.path();
        dinner_after_the_clinic(root, "personal", json!([]));
        seed_activity(root, "173000_600", &[]);
        let day = root.join("facets/personal/experiences/20260304.jsonl");
        let mut walk = row("exp_walk", "Walk", &["173000_600"]);
        walk["started_at"] = json!("2026-03-04T17:30:00");
        walk["ended_at"] = json!("2026-03-04T17:40:00");
        let evening = std::fs::read_to_string(&day).unwrap();
        std::fs::write(&day, format!("{evening}{walk}\n")).unwrap();
        let order = || -> Vec<String> {
            let listed = week(root, &[AdmittedCategory::Facets]);
            let ids = listed.iter().map(|one| one["id"].as_str().unwrap());
            ids.map(str::to_owned).collect()
        };
        assert_eq!(order(), ["exp_evening", "exp_walk"]);
        hide(root, "clinic");
        assert_eq!(order(), ["exp_walk", "exp_evening"]);
    }

    /// The real delete, on an Experience the journal wrote. A title the owner wrote
    /// is theirs, and stays.
    #[test]
    fn what_a_delete_left_for_the_journal_to_write_again_isnt_told() {
        const TITLE: &str = "Dinner, then the Grove Street clinic";
        let all = [
            AdmittedCategory::Facets,
            AdmittedCategory::Entities,
            AdmittedCategory::Places,
        ];
        for own_title in [false, true] {
            let dir = personal();
            let root = dir.path();
            for (id, name) in [("maya", "Maya Lin"), ("noor", "Noor Haddad")] {
                seed_person(root, id, name, false);
            }
            for segment in ["180000_600", "183000_300"] {
                let at = root.join("chronicle/20260304/watch").join(segment);
                std::fs::create_dir_all(&at).unwrap();
                std::fs::write(at.join("stream.json"), "{}").unwrap();
            }
            seed_activity(root, "180000_600", &[("maya", "Maya Lin")]);
            seed_activity(root, "183000_300", &[("noor", "Noor Haddad")]);
            let mut evening = row("exp_evening", TITLE, &["180000_600", "183000_300"]);
            evening["entity_refs"] = json!(["maya", "noor"]);
            evening["locations"] = json!(["Grove Street"]);
            evening["owner_holds"] = json!({"title": own_title});
            write_rows(root, "personal", &[format!("{evening}\n")]);
            for before in each_way(root, &all) {
                assert_eq!(before["title"], TITLE);
                assert_eq!(before["locations"], json!(["Grove Street"]));
                assert_eq!(each(&before, "people", "entity_id"), ["maya", "noor"]);
            }

            std::fs::remove_dir_all(root.join("chronicle/20260304/watch/183000_300")).unwrap();
            let [day, stream, segment] = ["20260304", "watch", "183000_300"].map(str::to_owned);
            let acts = root.join("facets/personal/activities/20260304.jsonl");
            let kept: String = std::fs::read_to_string(&acts)
                .unwrap()
                .lines()
                .filter(|line| !line.contains("183000_300"))
                .map(|line| format!("{line}\n"))
                .collect();
            std::fs::write(&acts, kept).unwrap();
            let cut = solstone_core_facets::cascade_experiences_for_removed_segments(
                root,
                &[(day.clone(), stream.clone(), segment)],
                &[(
                    day,
                    "personal".to_owned(),
                    stream,
                    "social_183000_300".to_owned(),
                )],
                &[],
                solstone_core_facets::CutBy::Trash("t1"),
                &mut solstone_core_facets::ExperienceDays::default(),
                "2026-03-04T22:00:00Z",
            )
            .unwrap();
            assert_eq!(cut.changed_files.len(), 1, "{cut:?}");
            for after in each_way(root, &all) {
                assert_eq!(after["title"], if own_title { TITLE } else { "" });
                assert_eq!(after.get("locations"), None);
                assert_eq!(after.get("people"), None);
                assert!(!after.to_string().contains("Noor"), "{after}");
                assert_eq!(after["activities"][0]["title"], "At 180000_600");
            }
        }
    }

    #[test]
    fn a_line_that_cant_be_read_doesnt_shift_which_experience_a_hit_is() {
        let dir = personal();
        let root = dir.path();
        let rows = [
            row("exp_first", "First", &[]),
            row("exp_second", "Second", &[]),
        ];
        let path = "facets/personal/experiences/20260304.jsonl";
        let (snapshot, _) = personal_with(root, &[AdmittedCategory::Facets]);
        for lines in [
            vec![format!("{}\n", rows[0]), format!("{}\n", rows[1])],
            vec![
                "{\"id\": \"exp_torn\n".to_owned(),
                format!("{}\n", rows[0]),
                format!("{}\n", rows[1]),
            ],
            vec![
                "\n".to_owned(),
                "[1]\n".to_owned(),
                format!("{}\n", rows[0]),
                format!("{}\n", rows[1]),
            ],
        ] {
            write_rows(root, "personal", &lines);
            let text = lines.concat();
            let indexed = solstone_core_format::content::produce_chunks(
                solstone_core_format::content::Family::Experience,
                path,
                &text,
            );
            assert_eq!(indexed.chunks.len(), 2, "{text}");
            let ids: Vec<Option<String>> = (0..2)
                .map(|idx| {
                    live_experience_for_indexed_hit(root, &snapshot, path, idx)
                        .map(|(record, ..)| record.id)
                })
                .collect();
            assert_eq!(
                ids,
                [Some("exp_first".to_owned()), Some("exp_second".to_owned())],
                "{text}"
            );
        }
    }

    #[test]
    fn a_hit_on_an_experience_from_a_merged_facet_reads_it_where_it_is_now() {
        let dir = personal();
        let root = dir.path();
        let merged = "123e4567-e89b-42d3-a456-426614174009";
        let (snapshot, id) = personal_with(root, &[AdmittedCategory::Facets]);
        std::fs::write(
            root.join("facets/retired.json"),
            json!({"names": {"old": {"state": "merged", "id": merged, "successor": id}}})
                .to_string(),
        )
        .unwrap();
        seed_activity(root, "180000_600", &[]);
        let mut moved = row("exp_moved", "Beacon", &["180000_600"]);
        moved["primary_facet"] = json!("old");
        moved["destination_id"] = json!(merged);
        write_rows(
            root,
            "personal",
            &["{torn\n".to_owned(), format!("{moved}\n")],
        );
        let path = "facets/personal/experiences/20260304.jsonl";
        // The torn line isn't counted, so the first entry is the moved one.
        let record = [0, 1]
            .into_iter()
            .find_map(|idx| live_experience_for_indexed_hit(root, &snapshot, path, idx))
            .unwrap()
            .0;
        assert_eq!(record.primary_facet, "personal");
        let dirs = BTreeSet::from(["personal".to_owned()]);
        let hydrated = solstone_core_facets::hydrate_experience(root, record, None);
        let experience =
            filter_hydrated_experience(root, &snapshot, &dirs, &hydrated, "Personal", None);
        assert_eq!(experience["activities"][0]["title"], "At 180000_600");
    }

    fn seed_experience(root: &Path, day: &str, segment: &str, people: &[&str]) {
        let id = format!("social_{segment}");
        let mut act = Map::new();
        act.insert("id".to_owned(), json!(id));
        act.insert("stream".to_owned(), json!("watch"));
        act.insert("activity".to_owned(), json!("social"));
        act.insert("description".to_owned(), json!("Dinner"));
        act.insert("segments".to_owned(), json!([segment]));
        let _ = append_activity_record(root, "personal", day, act).unwrap();
        let aref = ActivityRef {
            day: day.to_owned(),
            stream: "watch".to_owned(),
            id,
            facet: None,
        };
        let created = create_owner_experience(
            root,
            "personal",
            vec![aref.clone()],
            Some("Dinner".to_owned()),
            Some("Alex had dinner.".to_owned()),
            "owner",
            "2026-03-04T20:00:00Z",
        )
        .unwrap();
        apply_composed_experience(
            root,
            &solstone_core_facets::get_experience(root, "personal", day, &created.id)
                .unwrap()
                .unwrap(),
            ComposedExperienceUpdate {
                title: format!("Dinner {segment}"),
                summary: "Alex had dinner.".to_owned(),
                locations: Vec::new(),
                entity_refs: people.iter().map(|p| (*p).to_owned()).collect(),
                moments: vec![ExperienceMoment {
                    id: "m1".to_owned(),
                    started_at: format!("{}-{}-{} 18:00", &day[..4], &day[4..6], &day[6..]),
                    ended_at: format!("{}-{}-{} 18:10", &day[..4], &day[4..6], &day[6..]),
                    summary: "Alex arrived.".to_owned(),
                    activity_refs: vec![aref],
                    segment_refs: Vec::new(),
                    media_refs: Vec::new(),
                }],
                started_at: None,
                ended_at: None,
            },
            "2026-03-04T20:05:00Z",
        )
        .unwrap()
        .unwrap();
    }

    /// A week's Experiences hydrate from one read of the journal's entities (a
    /// read per Experience made `get_week` take ~50 s on a journal with ~24k
    /// entities) and come out exactly as hydrating and filtering each one on its
    /// own does, merged, hidden and unknown people included.
    #[test]
    fn range_experiences_from_one_entity_read_match_per_experience_hydration() {
        let dir = TempDir::new().unwrap();
        let root = dir.path();
        create_facet(root, "personal", "Personal", "", "#6366f1", "✨", None).unwrap();
        seed_person(root, "maya", "Maya Lin", false);
        seed_person(root, "secret_person", "Hidden Guest", true);
        std::fs::write(
            root.join("entities").join("retired.json"),
            json!({"ids": {"maya_old": {"state": "merged", "dir": "maya_old", "successor": "maya"}}})
                .to_string(),
        )
        .unwrap();
        seed_experience(root, "20260304", "180000_600", &["maya", "secret_person"]);
        seed_experience(
            root,
            "20260305",
            "190000_600",
            &["maya_old", "unknown_slug"],
        );
        seed_experience(root, "20260306", "200000_600", &[]);

        let principal = DispatchPrincipal {
            connection: "bearer:test",
            agent_identity: "test-agent",
        };
        let personal_id =
            solstone_core_facets::observe_facet_write_identity(root, "personal").unwrap();
        let facets = vec![(personal_id, "personal".to_owned(), "Personal".to_owned())];
        let snapshot = snapshot_with(
            &[AdmittedCategory::Facets, AdmittedCategory::Entities],
            None,
            ConnectionScope::WholeJournal,
        );
        let admitted: BTreeSet<String> = ["personal".to_owned()].into_iter().collect();
        let strip = |mut v: Value| {
            v.as_object_mut().unwrap().remove("reference");
            v
        };

        let list =
            collect_range_experiences(root, principal, &snapshot, &facets, "20260301", "20260307");
        assert_eq!(list.len(), 3);
        let merged: Vec<&str> = list[1]["people"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["entity_id"].as_str().unwrap())
            .collect();
        assert_eq!(merged, ["maya", "unknown_slug"]);
        let mut records =
            list_experiences_in_range(root, "personal", "20260301", "20260307", false).unwrap();
        records.sort_by(|a, b| {
            a.started_at
                .cmp(&b.started_at)
                .then_with(|| a.id.cmp(&b.id))
        });
        assert_eq!(records.len(), 3);
        for (row, rec) in list.into_iter().zip(records) {
            let one_by_one = filter_hydrated_experience(
                root,
                &snapshot,
                &admitted,
                &solstone_core_facets::hydrate_experience(root, rec, None),
                "Personal",
                None,
            );
            assert_eq!(strip(row), strip(one_by_one));
        }
        let records =
            list_experiences_in_range(root, "personal", "20260301", "20260307", false).unwrap();
        let listed = solstone_core_facets::hydrate_experiences(root, records.clone());
        for (from_list, rec) in listed.iter().zip(records) {
            let alone = solstone_core_facets::hydrate_experience(root, rec, None);
            assert_eq!(from_list.hydrated.people, alone.hydrated.people);
        }
        assert!(solstone_core_facets::hydrate_experiences(root, Vec::new()).is_empty());

        // The list hydrates from one read of the entities: a change after that
        // read is not seen, so nothing re-reads them per Experience.
        let context = ExperienceHydrationContext::load(root);
        seed_person(root, "maya", "Maya Lin", true);
        let rec = list_experiences_in_range(root, "personal", "20260304", "20260304", false)
            .unwrap()
            .remove(0);
        let held = hydrate_experience_with(root, rec.clone(), None, &context);
        assert_eq!(held.hydrated.people.len(), 1);
        assert_eq!(held.hydrated.people[0].entity_id, "maya");
        assert!(!context.hidden_ids().contains("maya"));
        let fresh = solstone_core_facets::hydrate_experience(root, rec, None);
        assert!(fresh.hydrated.people.is_empty());
    }
}
