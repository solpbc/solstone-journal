// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use solstone_core_location::{
    day::Entry,
    projection::{Reach, hidden_reach},
};
use solstone_core_transcripts::{SegmentTranscriptReadError, read_spoken_segment_lines};

#[cfg(feature = "glow-dev")]
pub(super) fn glows(ctx: &Context<'_>, q: &Query, mut p: Policy) -> Read<Batch> {
    use solstone_core_journal_io::paths::Segment;
    use std::cmp::Reverse;

    let root = ctx.journal_root;
    p.categories = [AdmittedCategory::Glows].into_iter().collect();
    let boundary = dispatch::segment_boundary(&p, None).ok_or_else(missing)?;
    let declarations =
        solstone_core_indexer_store::classification::FacetDeclarationSet::from_journal(root)
            .map_err(failed)?;
    let hides = crate::body_source::BodyHides::read(root);
    let mut batch = Batch::default();
    // Keep the newest days and break ties by start and stream. The durable
    // receipts narrow the search. They do not authorize access to a segment.
    let mut candidates = std::collections::BTreeSet::new();
    for receipt in solstone_core_segment::glow::received(root).map_err(failed)? {
        check(ctx)?;
        let Some([day, stream, key]) = receipt else {
            batch.partial = true;
            continue;
        };
        if day >= q.from && day <= q.to {
            candidates.insert((Reverse(day), key, stream));
            if candidates.len() > 4096 {
                candidates.pop_last();
                batch.partial = true;
            }
        }
    }
    for (Reverse(day), key, stream) in candidates {
        check(ctx)?;
        let Some(segment) = Segment::resolve_exact(root, &day, &stream, &key).map_err(failed)?
        else {
            continue;
        };
        let dir = segment.path();
        let id = segment.record_identity().map_err(failed)?;
        let live = || {
            crate::source_release::check_segment_transcript_release(root, &day, id.stream, id.name)
        };
        if !live()
            || crate::may_see::segment_shown_within(
                root,
                &boundary,
                &declarations,
                &hides,
                &day,
                id.stream,
                id.name,
                &segment,
            )
            .is_none()
        {
            continue;
        }
        let Some(reading) = solstone_core_segment::glow::owner_lines(dir) else {
            batch.partial = true;
            continue;
        };
        check(ctx)?;
        if !live() {
            continue;
        }
        batch.partial |= reading.incomplete_voice;
        for line in reading.lines {
            if batch.rows.len() == 10_000 {
                batch.partial = true;
                return Ok(batch);
            }
            batch.push(Row::new(json!({"day":iso(&day)?, "text":line.text})));
        }
    }
    Ok(batch)
}

pub(super) fn read(ctx: &Context<'_>, q: &Query, p: &Policy) -> Read<Batch> {
    let mut batch = Batch::default();
    match q.op.as_str() {
        "places" => places(ctx, q, &mut batch)?,
        "bodyDays" => body(ctx, q, p, &mut batch)?,
        _ => speech(ctx, q, p, &mut batch)?,
    }
    Ok(batch)
}

fn places(ctx: &Context<'_>, q: &Query, b: &mut Batch) -> Read<()> {
    let root = ctx.journal_root;
    let mut counts = BTreeMap::<String, (String, usize)>::new();
    // A stay is listed on every day it covers, and is one visit.
    let mut counted = std::collections::BTreeSet::new();
    'dates: for dates in q.days()?.chunks(7) {
        check(ctx)?;
        let (store, days) =
            crate::tools::week::admitted_locations(root, dates).ok_or_else(missing)?;
        for day in days {
            for entry in &day.entries {
                check(ctx)?;
                if b.rows.len() >= 10000 {
                    b.partial = true;
                    break 'dates;
                }
                if matches!(entry, Entry::Unreadable { .. }) {
                    b.partial = true;
                    continue;
                }
                if !matches!(entry, Entry::Stay { .. } | Entry::Visit { .. })
                    || hidden_reach(&store, entry) != Reach::Clear
                {
                    continue;
                }
                let Some(v) = crate::places_view::build_entry_item(
                    &store,
                    &day,
                    entry,
                    solstone_core_format::content::kinds::PlacesPrecision::Full,
                    false,
                    &mut 0,
                    &mut false,
                ) else {
                    continue;
                };
                let ends = match entry {
                    Entry::Visit {
                        device,
                        arrival: Some(arrival),
                        departure: Some(departure),
                        ..
                    } => Some((
                        day.devices[*device].key.clone(),
                        arrival.utc.as_second(),
                        departure.utc.as_second(),
                    )),
                    _ => None,
                };
                if let Some(id) = v["place_id"].as_str()
                    && ends.is_none_or(|ends| counted.insert(ends))
                {
                    counts
                        .entry(id.into())
                        .or_insert_with(|| (v["place"].as_str().unwrap_or_default().into(), 0))
                        .1 += 1;
                }
                let date = |end: &str| v[end].as_str().map(iso).transpose();
                b.push(Row::new(json!({"day":iso(&day.day)?,"start":v["start"],"start_day":date("start_day")?,"end":v["end"],"end_day":date("end_day")?,"place_id":v["place_id"],"name":v["place"],"area":v["area"],"lat":v["lat"],"lon":v["lon"]})).day(&day.day));
            }
        }
    }
    let mut ranks: Vec<_> = counts.into_iter().collect();
    ranks.sort_by_key(|(_, (_, n))| std::cmp::Reverse(*n));
    b.partial |= ranks.len() > 32;
    b.detail = Some(Value::Array(
        ranks
            .into_iter()
            .take(32)
            .map(|(id, (name, visits))| json!({"id":id,"name":name,"visits":visits}))
            .collect(),
    ));
    Ok(())
}

fn body(ctx: &Context<'_>, q: &Query, p: &Policy, b: &mut Batch) -> Read<()> {
    let mut days = q.days()?;
    if let Some(date) = solstone_core_time::parse_day(&q.from).and_then(|d| d.yesterday().ok()) {
        days.insert(0, solstone_core_time::day_key(date))
    }
    let mut unread = false;
    let (summaries, _) = crate::body_source::week_totals_checked(
        ctx.journal_root,
        p,
        &days,
        ctx.cancelled.as_ref(),
        Some(&mut b.partial),
        &mut unread,
    )
    .map_err(failed)?;
    b.partial |= unread;
    for (day, v) in summaries {
        if day < q.from || day > q.to {
            continue;
        }
        let mut fields = json!({"day":iso(&day)?});
        for kind in ["movement", "readings", "nights"] {
            let mut list = vec![];
            for r in v[kind].as_array().into_iter().flatten() {
                let mut item = json!({"source":r["source"],"recorded_by":r["recorded_by"]});
                if r.as_object()
                    .is_some_and(|m| m.keys().any(|k| k.ends_with("_note")))
                {
                    b.partial = true
                }
                for key in [
                    "steps",
                    "distance_m",
                    "active_energy_kcal",
                    "asleep_seconds",
                    "to_bed",
                    "waking",
                ] {
                    if !r[key].is_null() {
                        item[key] = r[key].clone()
                    }
                }
                for key in [
                    "resting_heart_rate_bpm",
                    "hrv_sdnn_ms",
                    "heart_rate_bpm",
                    "stages_seconds",
                ] {
                    if let Some(m) = r[key].as_object() {
                        let mut obj = Map::new();
                        for k in [
                            "min",
                            "max",
                            "count",
                            "min_at",
                            "max_at",
                            "deep",
                            "light",
                            "awake",
                            "rem",
                            "asleep",
                            "core",
                            "unspecified",
                        ] {
                            if let Some(value) = m.get(k) {
                                obj.insert(k.into(), value.clone());
                            }
                        }
                        item[key] = Value::Object(obj);
                    }
                }
                list.push(compact(item));
            }
            fields[kind] = Value::Array(list);
        }
        b.push(Row::new(fields).day(&day))
    }
    Ok(())
}

fn offset(clock: &solstone_core_transcripts::SegmentClock, time: &str) -> Option<u32> {
    let t = time.parse::<jiff::civil::Time>().ok()?;
    let secs = t.hour() as u32 * 3600 + t.minute() as u32 * 60 + t.second() as u32;
    (secs < clock.exclusive_end_seconds)
        .then_some(secs)?
        .checked_sub(clock.start_seconds)?
        .checked_mul(1000)
}

fn speech(ctx: &Context<'_>, q: &Query, p: &Policy, b: &mut Batch) -> Read<()> {
    let root = ctx.journal_root;
    let facet = q.facet.as_deref();
    let names = crate::tools::speaker_counts::visible_people(root, p, facet).map_err(failed)?;
    let voices = solstone_core_talent_runtime::agent_speakers(root);
    let labels = crate::possible_names::ConnectionPossibleNames::new(root, p);
    let declarations =
        solstone_core_indexer_store::classification::FacetDeclarationSet::from_journal(root)
            .map_err(failed)?;
    let hides = crate::body_source::BodyHides::read(root);
    let boundary = dispatch::segment_boundary(p, facet).ok_or_else(missing)?;
    let mut counts = BTreeMap::<String, (String, usize, Target)>::new();
    let days = solstone_core_journal_io::paths::day_dirs(root).map_err(failed)?;
    let mut segments = 0;
    for day in q.days()? {
        if !days.contains_key(&day) {
            continue;
        }
        let (listed, unread) =
            crate::segment_span::day_segments(root, p, &day, None, None, None).map_err(failed)?;
        b.partial |= unread > 0;
        for item in listed {
            check(ctx)?;
            segments += 1;
            if segments > 4096 {
                b.partial = true;
                break;
            }
            let live = || {
                crate::source_release::check_segment_transcript_release(
                    root,
                    &day,
                    &item.stream,
                    &item.name,
                )
            };
            if !live()
                || crate::may_see::segment_shown_within(
                    root,
                    &boundary,
                    &declarations,
                    &hides,
                    &day,
                    &item.stream,
                    &item.name,
                    &item.segment,
                )
                .is_none()
            {
                continue;
            }
            let spoken = read_spoken_segment_lines(
                &item.segment,
                voices.as_ref(),
                labels.labels(item.segment.path()).as_ref(),
                Some(&p.categories),
            );
            if !live() {
                continue;
            }
            let lines = match spoken {
                Ok(s) => s.lines,
                Err(SegmentTranscriptReadError::NoPermittedFiles) => continue,
                Err(_) => {
                    b.partial = true;
                    continue;
                }
            };
            let screen = if q.op == "transcriptLines" {
                crate::screen_picture::frame_source(root, item.segment.path(), &item.stream)
            } else {
                None
            };
            for line in lines {
                let target = Target::Recording {
                    day: day.clone(),
                    stream: item.stream.clone(),
                    segment: item.name.clone(),
                    moment: None,
                };
                let person = line
                    .speaker_entity_id
                    .as_ref()
                    .filter(|id| names.contains_key(*id));
                let (id, label) = if line.is_owner {
                    ("owner", "Owner")
                } else if let Some(id) = person {
                    (id.as_str(), names[id].as_str())
                } else {
                    ("unknown", "Unknown")
                };
                if q.op == "speakers" {
                    let count = counts
                        .entry(id.into())
                        .or_insert_with(|| (label.into(), 0, target.clone()));
                    count.1 += 1;
                    count.2 = target;
                } else {
                    if b.rows.len() == 10_000 {
                        b.partial = true;
                        return Ok(());
                    }
                    let mut text = line.text.as_str();
                    if let Some(time) = &line.time
                        && let Some(plain) = text.strip_prefix(&format!("[{time}] "))
                    {
                        text = plain
                    }
                    if let Some(speaker) = &line.speaker
                        && let Some(plain) = text.strip_prefix(&format!("{speaker}: "))
                    {
                        text = plain
                    }
                    let mut row=Row::new(json!({"day":iso(&day)?,"time":line.time,"speaker":line.speaker,"speaker_id":id,"speaker_candidate":line.speaker_candidate,"untimed":line.untimed,"text":text})).open(target);
                    if let Some((display, version)) = &screen
                        && let Some(ms) = item
                            .clock
                            .as_ref()
                            .zip(line.time.as_deref())
                            .and_then(|(c, t)| offset(c, t))
                    {
                        row = row.source(Source::Screen {
                            day: day.clone(),
                            stream: item.stream.clone(),
                            segment: item.name.clone(),
                            offset: ms,
                            display: display.clone(),
                            version: *version,
                        });
                    }
                    b.push(row);
                }
            }
        }
        if segments > 4096 {
            break;
        }
    }
    let mut rows: Vec<_> = counts.into_iter().collect();
    rows.sort_by_key(|(_, (_, count, _))| std::cmp::Reverse(*count));
    for (id, (name, lines, target)) in rows {
        b.push(Row::new(json!({"id":id,"name":name,"lines":lines})).open(target))
    }
    Ok(())
}
