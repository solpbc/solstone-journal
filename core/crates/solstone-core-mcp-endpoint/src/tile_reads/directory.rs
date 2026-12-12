// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::people_view::OwnerIdentity;
use crate::tools::activities;

pub(super) fn read(ctx: &Context<'_>, q: &Query, p: &Policy) -> Read<Batch> {
    let root = ctx.journal_root;
    let mut b = Batch::default();
    let mut facets = vec![];
    for (id, dir, decl) in dispatch::available_facets(root, p).map_err(failed)? {
        if !q.matches(&id) {
            continue;
        }
        if q.op == "facets"
            && let Some(d) = decl
        {
            b.push(Row::new(
                json!({"id":id,"name":d.title,"description":d.description}),
            ));
        }
        facets.push((id, dir));
    }
    facets.sort();
    match q.op.as_str() {
        "facets" => b.rows.sort_by_key(|r| r.fields["id"].to_string()),
        "entities" | "entity" => entities(ctx, q, p, &facets, &mut b)?,
        "coPresence" => presence(ctx, q, p, &facets, &mut b)?,
        _ => activity(ctx, q, p, &facets, &mut b)?,
    }
    Ok(b)
}

fn presence(
    ctx: &Context<'_>,
    q: &Query,
    p: &Policy,
    facets: &[(String, String)],
    b: &mut Batch,
) -> Read<()> {
    let root = ctx.journal_root;
    let summary = crate::people_view::people_range(
        root,
        None,
        p,
        facets,
        &q.from,
        &q.to,
        &OwnerIdentity::load(root),
        &mut BTreeMap::new(),
        Some(ctx.cancelled.as_ref()),
        |folder, facet| Ok(chosen(root, folder, facet).is_some()),
    )
    .map_err(failed)?;
    b.partial = summary.people_truncated || summary.co_occurrence_truncated;
    let mut ids = BTreeSet::new();
    let mut list = vec![];
    let mut used = 2;
    for v in summary.people {
        let row = json!({"id":v["id"],"name":v["name"],"days":v["days"],"activities":v["activities"],"facets":v["facets"],"has_photo":v["has_photo"]});
        used += size(&row)? + 1;
        if used > 8192 {
            b.partial = true;
            break;
        }
        ids.insert(v["id"].to_string());
        list.push(row);
    }
    b.detail = Some(Value::Array(list));
    for e in summary.co_occurrence {
        if ids.contains(&e["a"].to_string()) && ids.contains(&e["b"].to_string()) {
            b.push(Row::new(
                json!({"a":e["a"],"b":e["b"],"days":e["days"],"activities":e["activities"]}),
            ));
        } else {
            b.partial = true
        }
    }
    Ok(())
}

/// Read the authoritative choice directly. The ordinary serving helper can
/// repair photo.jpg, which a read-only tile must never do.
pub(super) fn chosen(root: &Path, folder: &str, facet: &str) -> Option<([u8; 32], Vec<u8>)> {
    use solstone_core_entity::faceprints as fp;
    if !fp::enabled(root).ok()? {
        return None;
    }
    let (archive, state) = fp::load_in_dir(root, folder).ok()?;
    let photo = state.decision.photo?;
    let face = archive?
        .faces
        .into_iter()
        .find(|f| f.metadata.key == photo.face.metadata.key && !f.metadata.rejected)?;
    let key = &face.metadata.key;
    let (day, stream, name) = (&key.day, &key.stream, &key.segment_key);
    if day > &dispatch::owner_today_day_key(root)
        || !crate::source_release::check_segment_transcript_release(root, day, stream, name)
    {
        return None;
    }
    let segment =
        solstone_core_journal_io::paths::Segment::resolve_exact(root, day, stream, name).ok()??;
    crate::may_see::segment_shown(
        root,
        &policy(),
        &crate::body_source::BodyHides::read(root),
        None,
        day,
        stream,
        name,
        &segment,
    )?;
    let mut hash = Sha256::new();
    hash.update(serde_json::to_vec(&face.metadata.key).ok()?);
    hash.update(&photo.jpeg);
    face.metadata
        .activities
        .iter()
        .any(|v| serde_json::from_str::<[String; 3]>(v).is_ok_and(|keys| keys[0] == facet))
        .then_some((hash.finalize().into(), photo.jpeg))
}

fn entities(
    ctx: &Context<'_>,
    q: &Query,
    p: &Policy,
    facets: &[(String, String)],
    b: &mut Batch,
) -> Read<()> {
    let root = ctx.journal_root;
    let identities = solstone_core_facets::read_identity_map(root).map_err(failed)?;
    let photos = solstone_core_entities::photos::enabled(root).map_err(failed)?;
    let mut found = BTreeMap::<String, Vec<_>>::new();
    for (fid, dir) in facets {
        for item in
            dispatch::read_scoped_entities_resolved(root, dir, &identities).map_err(failed)?
        {
            if q.entity.as_ref().is_some_and(|id| id != &item.entity_id)
                || item.blocked
                || item.detached
            {
                continue;
            }
            found
                .entry(item.entity_id.clone())
                .or_default()
                .push((fid, dir, item));
        }
    }
    let today = dispatch::owner_today_day_key(root);
    for (id, items) in found {
        check(ctx)?;
        let first = &items[0].2;
        let name = dispatch::entity_name(&first.identity);
        if q.q
            .as_ref()
            .is_some_and(|s| !name.to_lowercase().contains(&s.to_lowercase()))
        {
            continue;
        }
        let mut photo = None;
        let mut facet_ids = vec![];
        let mut notes = BTreeSet::new();
        for (fid, dir, person) in &items {
            facet_ids.push(*fid);
            if photos
                && photo.is_none()
                && let Some((hash, _)) = chosen(root, &person.entity_dir, dir)
            {
                photo = Some((person.entity_dir.clone(), (*dir).clone(), hash));
            }
            if q.op == "entity" {
                let path = solstone_core_facets::facet_links::LinkDirs::for_facet(root, dir)
                    .observations_rel(&person.relationship_dir);
                let boundary = dispatch::boundary(p, Some(AdmittedCategory::Entities), Some(fid));
                let scan = solstone_core_indexer_query::scan_indexed_observation_entries(
                    root,
                    &boundary,
                    &path,
                    Some(&today),
                    256 * 1024,
                )
                .map_err(failed)?;
                b.partial |= scan.oversized_skipped;
                if scan.rows.is_empty() {
                    continue;
                }
                let live = crate::activity_admit::read_contained_source(root, &path)
                    .and_then(|bytes| indexed::live_chunks(&path, &bytes))
                    .unwrap_or_default();
                for note in scan.rows {
                    check(ctx)?;
                    if live.get(note.idx as usize) != Some(&note.content) {
                        b.partial = true;
                        continue;
                    }
                    if let Some(text) = dispatch::clean_note_entry(&note.content) {
                        notes.insert((std::cmp::Reverse(note.observed_day), text, *fid));
                    }
                }
            }
        }
        let mut v = compact(
            json!({"id":id,"name":name,"type":first.identity["type"].as_str(),"facets":facet_ids,"has_photo":photo.is_some()}),
        );
        if q.op == "entity" {
            if let Some(description) = first.identity["description"].as_str() {
                v["description"] = json!(description)
            }
            b.detail = Some(v);
            for (std::cmp::Reverse(day), text, facet) in notes {
                b.push(Row::new(
                    json!({"text":text,"facet":facet,"day":day.as_deref().map(iso).transpose()?}),
                ));
            }
        } else {
            b.push(
                Row::new(v)
                    .source(Source::Person(photo))
                    .open(Target::Person { id }),
            );
        }
    }
    Ok(())
}

struct CopyRecord {
    day: String,
    dir: String,
    fid: String,
    record: Map<String, Value>,
    participants: BTreeMap<String, String>,
}

fn activity(
    ctx: &Context<'_>,
    q: &Query,
    p: &Policy,
    facets: &[(String, String)],
    b: &mut Batch,
) -> Read<()> {
    let root = ctx.journal_root;
    let owner = OwnerIdentity::load(root);
    let identities = solstone_core_facets::read_identity_map(root).map_err(failed)?;
    let mut total = 0;
    let mut groups = BTreeMap::<String, usize>::new();
    let mut by_day = BTreeMap::<String, Vec<CopyRecord>>::new();
    let mut scanned = 0;
    let mut remaining = 32 * 1024 * 1024;
    'files: for (fid, dir) in facets {
        check(ctx)?;
        let people: BTreeMap<_, _> =
            dispatch::read_scoped_entities_resolved(root, dir, &identities)
                .map_err(failed)?
                .into_iter()
                .filter(|item| {
                    !item.blocked && !item.detached && !owner.matches_id(&item.entity_id)
                })
                .map(|item| (item.entity_id, dispatch::entity_name(&item.identity)))
                .collect();
        for day in solstone_core_facets::list_activity_day_stems(root, dir).map_err(failed)? {
            if day < q.from || day > q.to {
                continue;
            }
            check(ctx)?;
            let path = format!("facets/{dir}/activities/{day}.jsonl");
            let Some(bytes) = crate::activity_admit::read_contained_source(root, &path) else {
                b.partial = true;
                continue;
            };
            if bytes.len() > remaining {
                b.partial = true;
                break 'files;
            }
            remaining -= bytes.len();
            let Ok(records) = solstone_core_facets::parse_activity_records_strict(&bytes) else {
                b.partial = true;
                continue;
            };
            let judged = crate::may_see::ActivityDay::new(root, p, dir, &day, &records);
            for record in &records {
                scanned += 1;
                if scanned > 10_000 {
                    b.partial = true;
                    break 'files;
                }
                if !matches!(judged.shows(record), crate::may_see::Shown::Yes)
                    || solstone_core_facets::is_body_record(record)
                {
                    continue;
                }
                let participants = record
                    .get("participation")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter(|entry| matches!(entry["role"].as_str(), Some("attendee" | "heard")))
                    .filter_map(|entry| people.get_key_value(entry["entity_id"].as_str()?))
                    .map(|(id, name)| (id.clone(), name.clone()))
                    .collect();
                by_day.entry(day.clone()).or_default().push(CopyRecord {
                    day: day.clone(),
                    dir: dir.clone(),
                    fid: fid.clone(),
                    record: record.clone(),
                    participants,
                });
            }
        }
    }
    for (day, mut items) in by_day {
        check(ctx)?;
        items.sort_by_cached_key(|item| {
            activities::sort_activity_key(&day, &item.fid, &item.record)
        });
        for moment in solstone_core_facets::merge_moment_copies(
            items,
            |item| item.day.as_str(),
            |item| &item.record,
        ) {
            let primary = moment.primary;
            let r = &primary.record;
            let fid = &primary.fid;
            let Some(id) = r.get("id").and_then(Value::as_str) else {
                b.partial = true;
                continue;
            };
            let mut admitted = primary.participants;
            for copy in moment.copies {
                admitted.extend(copy.participants)
            }
            if q.entity
                .as_ref()
                .is_some_and(|id| !admitted.contains_key(id))
            {
                continue;
            }
            let (participant_ids, participants): (Vec<_>, Vec<_>) = admitted.into_iter().unzip();
            let kind = activities::activity_kind(r);
            let (start, end, duration) = activities::activity_times_and_duration(r);
            let date = iso(&day)?;
            total += 1;
            if let Some(group) = q.group_by.as_deref() {
                let keys = match group {
                    "month" => vec![date[..7].into()],
                    "day" => vec![date],
                    "hour" => start
                        .and_then(|s| s.get(..2).map(str::to_owned))
                        .into_iter()
                        .collect(),
                    "facet" => vec![fid.clone()],
                    "activity" => kind.into_iter().collect(),
                    "person" => participant_ids,
                    _ => return Err(invalid()),
                };
                for key in keys {
                    *groups.entry(key).or_default() += 1
                }
            } else {
                b.push(Row::new(json!({"id":id,"facet":fid,"day":date,"start":start,"end":end,"duration_sec":duration,"kind":kind,"title":activities::activity_title(r),"participants":participants,"participant_ids":participant_ids})).open(Target::Activity{facet:primary.dir.clone(),day:day.clone(),id:id.to_owned()}));
            }
        }
    }
    if q.group_by.is_some() {
        b.detail = Some(json!(total));
        for (key, count) in groups {
            b.push(Row::new(json!({"key":key,"count":count})))
        }
    } else {
        b.rows.sort_by_cached_key(|r| {
            ["day", "start", "facet", "id"].map(|k| r.fields[k].to_string())
        });
    }
    Ok(())
}
