// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use jiff::Span;
use jiff::civil::Date;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use solstone_core_format::content::week_left_out::{LeftOut, read_left_out};
use solstone_core_home::weekly::{
    Said, SaidEvidence, TrustedSaid, WeekJudgment, calendar_week, checked_calendar_neighbors,
    format_week_intro, hide_pending_pages, resolve_day_cell_state, week_day,
};
use solstone_core_indexer_query::AdmittedCategory;
use solstone_core_journal_config::owner_week_start;
use solstone_core_time::{day_key, week_start};

use super::ToolError;
use crate::dispatch::{DispatchPrincipal, available_facets, codec};
use crate::permissions::ConnectionReadSnapshot;
use crate::references::{
    ActivityReference, LocationDayReference, ReferenceKind, ReferenceTarget, WeekRangeCursor,
};
use crate::registry::category_token;
use crate::segment_links::{LinkSubject, LiveTranscriptPages, issue_segment_links};

/// Maximum inclusive days one range request may span (one full leap year).
pub(crate) const MAX_RANGE_DAYS: usize = 366;
/// Maximum day rows returned in one non-compact range page.
pub(crate) const MAX_SPAN_PAGE_DAYS: usize = 100;
/// Soft serialized byte ceiling per range page, keeping results comfortably
/// inside hosted agent tool-result limits even when `include` is set.
pub(crate) const MAX_SPAN_PAGE_BYTES: usize = 96 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum WeekQuery {
    Single(Option<String>),
    Range {
        day_from: String,
        day_to: String,
        cursor: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ValidatedGetWeek {
    pub(crate) query: WeekQuery,
    pub(crate) include: BTreeSet<AdmittedCategory>,
    /// A compact date-range projection for body, places, or entities.
    pub(crate) compact: bool,
}

pub(crate) const SUMMARY_KINDS: &[AdmittedCategory] = &[
    AdmittedCategory::Body,
    AdmittedCategory::Places,
    AdmittedCategory::Photos,
    AdmittedCategory::Notes,
    AdmittedCategory::Entities,
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WeekParams {
    #[serde(default)]
    week: Option<Value>,
    #[serde(default)]
    day_from: Option<Value>,
    #[serde(default)]
    day_to: Option<Value>,
    #[serde(default)]
    cursor: Option<Value>,
    #[serde(default)]
    include: Vec<String>,
    #[serde(default)]
    compact: bool,
}

fn parse_optional_day(value: Option<Value>) -> Result<Option<String>, ToolError> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => {
            if s.len() > super::MAX_DAY_BYTES {
                return Err(ToolError::InvalidInput);
            }
            let Some(day) = super::normalize_day(Some(s))? else {
                return Err(ToolError::InvalidInput);
            };
            if week_day(&day).is_none() {
                return Err(ToolError::InvalidInput);
            }
            Ok(Some(day))
        }
        Some(_) => Err(ToolError::InvalidInput),
    }
}

fn parse_optional_cursor(value: Option<Value>) -> Result<Option<String>, ToolError> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => {
            if s.is_empty() || s.len() > super::MAX_OPAQUE_REFERENCE_BYTES {
                return Err(ToolError::InvalidInput);
            }
            Ok(Some(s))
        }
        Some(_) => Err(ToolError::InvalidInput),
    }
}

pub(crate) fn validate(params: Option<&Value>) -> Result<ValidatedGetWeek, ToolError> {
    let params = match params {
        None | Some(Value::Null) => {
            return Ok(ValidatedGetWeek {
                query: WeekQuery::Single(None),
                include: BTreeSet::new(),
                compact: false,
            });
        }
        Some(val) => val,
    };
    let params = serde_json::from_value::<WeekParams>(params.clone())
        .map_err(|_| ToolError::InvalidInput)?;

    // Any day names its week, written either way a day is elsewhere.
    let week = parse_optional_day(params.week)?;
    let day_from = parse_optional_day(params.day_from)?;
    let day_to = parse_optional_day(params.day_to)?;
    let cursor = parse_optional_cursor(params.cursor)?;

    if params.include.len() > SUMMARY_KINDS.len() {
        return Err(ToolError::InvalidInput);
    }
    let include: BTreeSet<AdmittedCategory> = params
        .include
        .iter()
        .map(|word| {
            AdmittedCategory::from_stored_word(word)
                .filter(|kind| SUMMARY_KINDS.contains(kind))
                .ok_or(ToolError::InvalidInput)
        })
        .collect::<Result<_, _>>()?;
    let compact_kind_ok = include.len() == 1
        && (include.contains(&AdmittedCategory::Body)
            || include.contains(&AdmittedCategory::Places)
            || include.contains(&AdmittedCategory::Entities));
    if params.compact && (!compact_kind_ok || day_from.is_none() || day_to.is_none()) {
        return Err(ToolError::InvalidInput);
    }

    if params.compact && include.contains(&AdmittedCategory::Entities) && cursor.is_some() {
        return Err(ToolError::InvalidInput);
    }

    let has_range_arg = day_from.is_some() || day_to.is_some() || cursor.is_some();
    if week.is_some() && has_range_arg {
        return Err(ToolError::WeekRangeArguments);
    }

    let query = match (day_from, day_to) {
        (None, None) => {
            if cursor.is_some() {
                return Err(ToolError::WeekRangeArguments);
            }
            WeekQuery::Single(week)
        }
        (Some(from), Some(to)) => {
            let (Some(from_date), Some(to_date)) = (week_day(&from), week_day(&to)) else {
                return Err(ToolError::InvalidInput);
            };
            let span_days = from_date
                .until(to_date)
                .map_err(|_| ToolError::WeekRangeArguments)?
                .get_days();
            if span_days < 0 || span_days >= MAX_RANGE_DAYS as i32 {
                return Err(ToolError::WeekRangeArguments);
            }
            WeekQuery::Range {
                day_from: from,
                day_to: to,
                cursor,
            }
        }
        _ => return Err(ToolError::WeekRangeArguments),
    };

    Ok(ValidatedGetWeek {
        query,
        include,
        compact: params.compact,
    })
}

pub(crate) struct WeekRead {
    pub(crate) value: Value,
    pub(crate) count: usize,
    pub(crate) targets: Vec<String>,
}

fn single_week(journal: &Path, day: Option<&str>) -> Result<(Date, Date), ToolError> {
    let date = match day {
        Some(key) => week_day(key).ok_or(ToolError::InvalidInput)?,
        None => jiff::Timestamp::now()
            .to_zoned_datetime(solstone_core_journal_config::owner_zone(journal))
            .date(),
    };
    let start = week_start(date, owner_week_start(journal));
    let end = start
        .checked_add(Span::new().days(6))
        .map_err(|_| ToolError::InvalidInput)?;
    Ok((start, end))
}

fn agent_day_state<'a>(stored: &'a str, memory_key: Option<&str>, left_out: &LeftOut) -> &'a str {
    match left_out {
        LeftOut::Keys(keys) => resolve_day_cell_state(stored, memory_key, keys),
        // What is left out isn't fully known: no memory is taken as on the page.
        LeftOut::Partly(..) | LeftOut::Unreadable if stored == "memory" => "not_on_page",
        LeftOut::None | LeftOut::Partly(..) | LeftOut::Unreadable => stored,
    }
}

fn week_entry_visible(key: &str, left_out: &LeftOut) -> bool {
    match left_out {
        LeftOut::None => true,
        LeftOut::Keys(keys) => !keys.contains(key),
        LeftOut::Partly(..) | LeftOut::Unreadable => false,
    }
}

pub(crate) fn read_week(
    journal: &Path,
    request: &ValidatedGetWeek,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
) -> Result<WeekRead, ToolError> {
    #[cfg(feature = "social-memory-dev")]
    if snapshot.categories.contains(&AdmittedCategory::Shared) {
        let owner_week_allowed = matches!(
            snapshot.scope,
            solstone_core_indexer_query::ConnectionScope::WholeJournal
        ) && snapshot.categories.contains(&AdmittedCategory::Facets)
            && snapshot.categories.contains(&AdmittedCategory::Transcripts);
        if !owner_week_allowed {
            if !request.include.is_empty() {
                return Err(ToolError::InvalidInput);
            }
            let (key, from, to) = match &request.query {
                WeekQuery::Single(day) => {
                    let (start, end) = single_week(journal, day.as_deref())?;
                    ("week", day_key(start), day_key(end))
                }
                WeekQuery::Range {
                    day_from,
                    day_to,
                    cursor: None,
                } => ("range", day_from.clone(), day_to.clone()),
                WeekQuery::Range { .. } => return Err(ToolError::InvalidInput),
            };
            let mut read = WeekRead {
                value: json!({key: {"start": from, "end": to}, "next_cursor": null}),
                count: 0,
                targets: vec![],
            };
            crate::shared::add_week(journal, principal, snapshot, &mut read, &from, &to)?;
            return Ok(read);
        }
    }
    match &request.query {
        WeekQuery::Single(week) => {
            let (start, end) = single_week(journal, week.as_deref())?;
            project_week(journal, start, end, principal, snapshot, &request.include)
        }
        WeekQuery::Range {
            day_from,
            day_to,
            cursor,
        } => project_range(
            journal,
            day_from,
            day_to,
            cursor.as_deref(),
            principal,
            snapshot,
            &request.include,
            RangePage {
                max_days: if request.compact {
                    MAX_RANGE_DAYS
                } else {
                    MAX_SPAN_PAGE_DAYS
                },
                max_bytes: MAX_SPAN_PAGE_BYTES,
                compact: request.compact,
            },
        ),
    }
}

fn project_week(
    journal: &Path,
    start: Date,
    end: Date,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    include: &BTreeSet<AdmittedCategory>,
) -> Result<WeekRead, ToolError> {
    let start_day = day_key(start);
    let end_day = day_key(end);
    let owner_zone = solstone_core_journal_config::owner_zone(journal);
    let now = jiff::Timestamp::now().to_zoned_datetime(owner_zone.clone());
    // The owner's zone chooses the week. A traveler can already have
    // recorded an activity on a day ahead of the journal's local date.
    let latest = solstone_core_indexer_query::today_anywhere(now.timestamp());
    let week_dates: Vec<Date> = (0..7)
        .map(|d| start + Span::new().days(d))
        .take_while(|d| day_key(*d) <= latest)
        .collect();
    let prev_dates = (1..=7)
        .filter_map(|d| start.checked_sub(Span::new().days(8 - d)).ok())
        .filter(|d| day_key(*d) <= latest);

    let available = available_facets(journal, snapshot).map_err(|_| ToolError::FileUnreadable)?;
    let facets: Vec<(String, String, String)> = available
        .into_iter()
        .map(|(id, dir, decl)| {
            let title = decl.as_ref().map_or_else(
                || dir.clone(),
                |v| {
                    if v.title.is_empty() {
                        dir.clone()
                    } else {
                        v.title.clone()
                    }
                },
            );
            (id, dir, title)
        })
        .collect();

    let mut prior_keys = BTreeSet::new();
    for date in prev_dates {
        let day_str = day_key(date);
        for (_, dir, _) in &facets {
            let rows = solstone_core_facets::read_activity_records_strict(journal, dir, &day_str)
                .map_err(|_| ToolError::FileUnreadable)?;
            let superseded =
                solstone_core_facets::superseded_record_ids(journal, dir, &day_str, &rows);
            for row in rows {
                if row.get("hidden").and_then(Value::as_bool).unwrap_or(false)
                    || solstone_core_facets::is_retired_plan(&row)
                    || solstone_core_facets::is_body_record(&row)
                    || row
                        .get("id")
                        .and_then(Value::as_str)
                        .is_some_and(|id| superseded.contains(id))
                {
                    continue;
                }
                let k = group_key_for_record(&row);
                if !k.is_empty() {
                    prior_keys.insert(k);
                }
            }
        }
    }

    struct Collected {
        record: Map<String, Value>,
        day: String,
        facet_id: String,
        facet_dir: String,
        facet_title: String,
        file_digest: String,
        record_identity: String,
        duration: u64,
        sort_key: (String, String, i64, String),
        /// The other facets holding a copy of this moment, by title, and
        /// those copies' facet directories and records.
        also_in: Vec<String>,
        copies: Vec<(String, Map<String, Value>)>,
        resolved_entities: Vec<String>,
    }

    let mut collected = Vec::new();
    // Body faces, composed for this connection: workouts, nights and sessions.
    let gate = crate::body_source::window_gate(journal, snapshot);
    // A body record or Strava line this connection would read with the body
    // permission, so the week says it needs it.
    let mut body_withheld = false;
    let mut body = Vec::new();
    // The windows body faces were composed from, for the audit.
    let mut windows = Vec::new();
    // Each facet's faces over the week, grouped once, the first time a day
    // file asks.
    let mut week_faces: BTreeMap<String, BTreeMap<String, Vec<_>>> = BTreeMap::new();
    let first_day = week_dates
        .first()
        .map(|date| solstone_core_time::day_key(*date));
    let last_day = week_dates
        .last()
        .map(|date| solstone_core_time::day_key(*date));
    for date in &week_dates {
        let day_str = solstone_core_time::day_key(*date);
        for (f_id, f_dir, f_title) in &facets {
            let rel_path = format!("facets/{f_dir}/activities/{day_str}.jsonl");
            let day_file_bytes = crate::activity_admit::read_contained_source(journal, &rel_path)
                .unwrap_or_default();
            if day_file_bytes.is_empty() {
                let rows =
                    solstone_core_facets::read_activity_records_strict(journal, f_dir, &day_str)
                        .map_err(|_| ToolError::FileUnreadable)?;
                if !rows.is_empty() {
                    return Err(ToolError::FileUnreadable);
                }
                continue;
            }
            let rows = solstone_core_facets::read_activity_records_strict(journal, f_dir, &day_str)
                .map_err(|_| ToolError::FileUnreadable)?;
            let file_digest = crate::activity_admit::hex_encode(&Sha256::digest(&day_file_bytes));

            let file_text =
                String::from_utf8(day_file_bytes).map_err(|_| ToolError::FileUnreadable)?;
            let mut line_identities = Vec::new();
            for line in file_text.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let Ok(Value::Object(rec)) = serde_json::from_str::<Value>(trimmed) else {
                    return Err(ToolError::FileUnreadable);
                };
                line_identities.push(crate::activity_admit::compute_record_identity(
                    &rec, trimmed,
                ));
            }
            if rows.len() != line_identities.len() {
                return Err(ToolError::FileUnreadable);
            }
            if !week_faces.contains_key(f_dir) {
                let faces = solstone_core_location::body_records::body_faces_range(
                    journal,
                    f_dir,
                    first_day.as_deref().unwrap_or(&day_str),
                    last_day.as_deref().unwrap_or(&day_str),
                    Some(&gate),
                    false,
                )
                .map_err(|_| ToolError::FileUnreadable)?;
                week_faces.insert(f_dir.clone(), faces);
            }
            let faces = week_faces
                .get(f_dir)
                .and_then(|faces| faces.get(&day_str))
                .map_or(&[][..], Vec::as_slice);

            // The same test every read of one of these records makes again.
            let judged =
                crate::may_see::ActivityDay::new(journal, snapshot, f_dir, &day_str, &rows);
            for (row, rec_id) in rows.into_iter().zip(line_identities) {
                match judged.shows(&row) {
                    crate::may_see::Shown::Yes => {}
                    crate::may_see::Shown::No => continue,
                    crate::may_see::Shown::NeedsBody => {
                        body_withheld = true;
                        continue;
                    }
                }
                if solstone_core_facets::is_body_record(&row) {
                    let id = row.get("id").and_then(Value::as_str);
                    if let Some(face) = faces
                        .iter()
                        .find(|face| Some(face.anchor.id.as_str()) == id)
                    {
                        crate::body_source::name_windows(
                            &mut windows,
                            crate::body_source::face_windows(face),
                        );
                        body.push((
                            day_str.clone(),
                            face.anchor.stored_start.clone(),
                            ActivityReference {
                                facet_id: f_id.clone(),
                                facet_dir: f_dir.clone(),
                                day: day_str.clone(),
                                record_identity: rec_id,
                                file_digest: file_digest.clone(),
                                unit_index: None,
                                source_binding: None,
                            },
                            f_title.clone(),
                            solstone_core_location::body_records::face_json(face),
                        ));
                    }
                    continue;
                }
                let (_, _, dur) = crate::tools::activities::activity_times_and_duration(&row);
                let sort_key = crate::tools::activities::sort_activity_key(&day_str, f_id, &row);
                collected.push(Collected {
                    record: row,
                    day: day_str.clone(),
                    facet_id: f_id.clone(),
                    facet_dir: f_dir.clone(),
                    facet_title: f_title.clone(),
                    file_digest: file_digest.clone(),
                    record_identity: rec_id,
                    duration: dur.unwrap_or(0),
                    sort_key,
                    also_in: Vec::new(),
                    copies: Vec::new(),
                    resolved_entities: Vec::new(),
                });
            }
        }
    }

    let collect_entities = include.contains(&AdmittedCategory::Entities)
        && snapshot.categories.contains(&AdmittedCategory::Entities);
    let owner = (collect_entities || !collected.is_empty())
        .then(|| crate::people_view::OwnerIdentity::load(journal));
    // A moment recorded in several facets counts once, and its time once,
    // as list_activities lists it.
    let mut entity_resolver =
        crate::tools::activities::ActivityEntityResolver::new(journal, snapshot)
            .sharing(owner.as_ref());
    collected.sort_by(|a, b| a.sort_key.cmp(&b.sort_key));
    let collected: Vec<Collected> = solstone_core_facets::merge_moment_copies(
        collected,
        |item| item.day.as_str(),
        |item| &item.record,
    )
    .into_iter()
    .map(|moment| {
        let mut primary = moment.primary;
        for copy in moment.copies {
            primary.also_in.push(copy.facet_title);
            primary.copies.push((copy.facet_dir, copy.record));
        }
        primary.resolved_entities = entity_resolver.resolve_moment(
            &primary.day,
            std::iter::once((primary.facet_dir.as_str(), &primary.record))
                .chain(primary.copies.iter().map(|(dir, rec)| (dir.as_str(), rec))),
        );
        primary
    })
    .collect();
    let mut photo_cache = BTreeMap::new();
    let mut people_by_day = BTreeMap::<String, BTreeSet<String>>::new();
    if collect_entities {
        for row in &collected {
            let people = crate::tools::activities::activity_people_in_context(
                crate::tools::activities::facet_records(&row.facet_dir, &row.record, &row.copies),
                None,
                None,
                None,
                owner.as_ref(),
            );
            people_by_day
                .entry(row.day.clone())
                .or_default()
                .extend(people.participants.into_iter().chain(people.heard));
        }
    }
    let activities_total = collected.len();
    let mut groups: BTreeMap<String, Vec<Collected>> = BTreeMap::new();
    for item in collected {
        let k = group_key_for_record(&item.record);
        groups.entry(k).or_default().push(item);
    }

    struct GroupRank {
        representative: Collected,
        recurrence: usize,
        duration: u64,
        participant_count: usize,
        novelty: u8,
        earliest_sort_key: (String, String, i64, String),
    }

    let mut ranked = Vec::new();
    for (k, mut items) in groups {
        let distinct_days: BTreeSet<&str> = items.iter().map(|it| it.day.as_str()).collect();
        let recurrence = distinct_days.len();
        let duration: u64 = items.iter().map(|it| it.duration).sum();
        let participant_count = items
            .iter()
            .map(|it| it.resolved_entities.len())
            .max()
            .unwrap_or(0);
        let novelty = if !prior_keys.contains(&k) { 1 } else { 0 };

        items.sort_by(|a, b| a.sort_key.cmp(&b.sort_key));
        let earliest_sort_key = items[0].sort_key.clone();
        let representative = items.remove(0);

        ranked.push(GroupRank {
            representative,
            recurrence,
            duration,
            participant_count,
            novelty,
            earliest_sort_key,
        });
    }

    ranked.sort_by(|a, b| {
        b.recurrence
            .cmp(&a.recurrence)
            .then_with(|| b.duration.cmp(&a.duration))
            .then_with(|| b.participant_count.cmp(&a.participant_count))
            .then_with(|| b.novelty.cmp(&a.novelty))
            .then_with(|| a.earliest_sort_key.cmp(&b.earliest_sort_key))
    });
    // One row from each day first, in that order, then fill any seats still
    // open from the same order. A recurring name stays one row, on its earliest day.
    let mut spread = Vec::new();
    let mut deferred = Vec::new();
    let mut seen_days = BTreeSet::new();
    for group in ranked {
        if seen_days.insert(group.representative.day.clone()) {
            spread.push(group);
            if spread.len() == 7 {
                break;
            }
        } else {
            deferred.push(group);
        }
    }
    if spread.len() < 7 {
        for group in deferred {
            if spread.len() == 7 {
                break;
            }
            spread.push(group);
        }
    }
    let ranked = spread;

    let zone_str =
        solstone_core_journal_config::zone_label(Some(&owner_zone), now.offset().seconds());

    let sources = crate::dispatch::source_labels(journal);
    let mut activities = Vec::new();
    let mut memories = Vec::new();
    let possible_names = crate::possible_names::ConnectionPossibleNames::new(journal, snapshot);
    let mut checker = LiveTranscriptPages::new(std::sync::Arc::clone(&possible_names), snapshot);
    for group in ranked {
        let rep = group.representative;
        let reference = crate::dispatch::activity_reference(
            principal,
            snapshot,
            ActivityReference {
                facet_id: rep.facet_id.clone(),
                facet_dir: rep.facet_dir.clone(),
                day: rep.day.clone(),
                record_identity: rep.record_identity.clone(),
                file_digest: rep.file_digest.clone(),
                unit_index: None,
                source_binding: None,
            },
        )
        .map_err(|_| ToolError::ReferenceNotFound)?;

        let (start, end, duration) =
            crate::tools::activities::activity_times_and_duration(&rep.record);
        let people = crate::tools::activities::activity_people_in_context(
            crate::tools::activities::facet_records(&rep.facet_dir, &rep.record, &rep.copies),
            Some(journal),
            Some(&rep.day),
            Some(&mut photo_cache),
            owner.as_ref(),
        );
        let entities = rep.resolved_entities;
        let title = crate::tools::activities::activity_title(&rep.record);

        let activity_content_kind = if solstone_core_format::content::is_strava_reading(&rep.record)
        {
            "body"
        } else {
            "facets"
        };
        let mut activity = json!({
            "title": title,
            "facet": rep.facet_title,
            "day": rep.day,
            "content_kind": activity_content_kind,
            "start": start,
            "end": end,
            "duration": duration,
            "participants": people.participants,
            "heard": people.heard,
            "in_photo": people.in_photo,
            "mentioned": people.mentioned,
            "on_screen": people.on_screen,
            "entities": entities,
            "reference": reference.clone(),
            "zone": zone_str,
        });
        if !people.corresponded.is_empty() {
            activity["corresponded"] = json!(people.corresponded);
        }
        crate::journal_links::activity(
            journal,
            &mut activity,
            &rep.facet_dir,
            &rep.day,
            &rep.record_identity,
        );
        if let Some(kind) = crate::tools::activities::activity_kind(&rep.record) {
            activity["kind"] = json!(kind);
        }
        if let Some(stream) = rep.record.get("stream").and_then(Value::as_str) {
            activity["source"] = json!(crate::dispatch::source_label(&sources, stream));
        }
        if people.unnamed_voices > 0 {
            activity["unnamed_voices"] = json!(people.unnamed_voices);
        }
        if !rep.also_in.is_empty() {
            activity["also_in"] = json!(rep.also_in);
        }
        activities.push(activity);

        let mem_text = format_memory_text(&title, start.as_deref(), end.as_deref());

        let rel_path = format!("facets/{}/activities/{}.jsonl", rep.facet_dir, rep.day);
        let mut single_subject = [LinkSubject {
            path: &rel_path,
            idx: 0,
            text: "",
            segments: Vec::new(),
            more_segments: false,
            activity_record: Some(&rep.record),
        }];
        let mut response_checks = 0;
        issue_segment_links(
            journal,
            principal,
            snapshot,
            &mut single_subject,
            48,
            48,
            &mut response_checks,
            &mut checker,
        );
        let refs = std::mem::take(&mut single_subject[0].segments);

        memories.push(json!({
            "day": rep.day,
            "text": mem_text,
            "source": reference,
            "refs": refs,
        }));
    }

    let local_days = &week_dates[..week_dates.partition_point(|day| *day <= now.date())];
    let saved = saved_days(journal, snapshot, local_days, start.weekday());
    let mut days = Vec::new();
    let mut said = Vec::new();
    let mut previous = None;
    let mut next = None;
    let mut targets = BTreeSet::new();
    if !saved.sources.is_empty() {
        let navigation = checked_calendar_neighbors(journal, start);
        if !navigation.failed {
            previous = navigation.previous;
            next = navigation.next.filter(|day| day <= &day_key(now.date()));
        }
        for source in saved.sources.values() {
            targets.insert(format!("week:{source}"));
        }
    }
    if !targets.contains(&format!("week:{start_day}")) {
        targets.insert(format!("calendar_week:{start_day}"));
    }
    for (day, state) in saved.states {
        let mut cell = json!({"day": day, "state": state});
        crate::journal_links::attach(
            journal,
            &mut cell,
            solstone_core_journal_link::Place::Day { day },
        );
        days.push(cell);
    }
    for entry in saved.said.into_values().flatten() {
        let mut quote = json!({"day": entry.day, "quote": entry.quote, "uri": entry.uri});
        if let Some((facet, day, id)) = parse_said_uri(&entry.uri) {
            crate::journal_links::activity(journal, &mut quote, facet, day, id);
        }
        said.push(quote);
    }

    let mut photos_roster: Option<crate::dispatch::WeekPhotoRoster> = None;
    if !include.is_empty() {
        let today = solstone_core_time::day_key(now.date());
        let served_days: Vec<_> = week_dates
            .iter()
            .map(|date| solstone_core_time::day_key(*date))
            .filter(|day| day <= &today)
            .collect();
        let mut body_days = BTreeMap::new();
        let mut body_summary_note = None;
        if !served_days.is_empty()
            && include.contains(&AdmittedCategory::Body)
            && snapshot.categories.contains(&AdmittedCategory::Body)
        {
            let mut unread = false;
            match crate::body_source::week_totals(journal, snapshot, &served_days, &mut unread) {
                Ok((totals, targets)) => {
                    body_days = totals;
                    windows.extend(targets);
                }
                Err(_) => unread = true,
            }
            body_summary_note = unread.then(|| ToolError::FileUnreadable.agent_message());
        }
        let mut places = BTreeMap::new();
        let mut places_note = None;
        if include.contains(&AdmittedCategory::Places)
            && let Some(precision) = snapshot.places_precision()
        {
            match week_places_summaries(journal, principal, snapshot, &served_days, precision) {
                Some(summaries) => places = summaries,
                None => places_note = Some(ToolError::FileUnreadable.agent_message()),
            }
        }
        let mut kind_summaries =
            prefetch_kind_summaries(journal, principal, snapshot, &served_days, include);
        if include.contains(&AdmittedCategory::Photos)
            && snapshot.categories.contains(&AdmittedCategory::Photos)
        {
            let clamped_end = if end_day < today { &end_day } else { &today };
            photos_roster = Some(
                kind_summaries
                    .get(&AdmittedCategory::Photos)
                    .map(|summary| {
                        summary.build_photos_roster(
                            journal,
                            principal,
                            snapshot,
                            None,
                            clamped_end,
                            crate::dispatch::MAX_ROSTER_PHOTOS,
                            crate::dispatch::MAX_ROSTER_PHOTOS_BYTES,
                        )
                    })
                    .unwrap_or_else(|| crate::dispatch::WeekPhotoRoster {
                        items: Vec::new(),
                        total: 0,
                        truncated: false,
                        count_is_lower_bound: false,
                        targets: Vec::new(),
                        error_note: None,
                    }),
            );
        }
        let mut cells: BTreeMap<_, _> = days
            .into_iter()
            .filter_map(|cell| Some((cell["day"].as_str()?.to_owned(), cell)))
            .collect();
        for key in served_days {
            let cell = cells.entry(key.clone()).or_insert_with(|| {
                let mut cell = json!({"day": key});
                crate::journal_links::attach(
                    journal,
                    &mut cell,
                    solstone_core_journal_link::Place::Day { day: key.clone() },
                );
                cell
            });
            let people = people_by_day.remove(&key).unwrap_or_default();
            let (summary, day_targets) = build_day_summary(
                snapshot,
                &key,
                include,
                &mut body_days,
                body_summary_note,
                &mut places,
                places_note,
                people,
                &mut kind_summaries,
            );
            windows.extend(day_targets);
            cell["summary"] = Value::Object(summary);
        }
        days = cells.into_values().collect();
    }

    let memory_days = memories
        .iter()
        .filter_map(|memory| memory["day"].as_str())
        .collect::<BTreeSet<_>>()
        .len();
    // A saved selection can be visible without a live activity row to count.
    let intro = if memory_days == 0 && days.iter().any(|cell| cell["state"] == "memory") {
        None
    } else {
        format_week_intro(memory_days, said.len())
    };

    body.sort_by(|left, right| (&left.0, &left.1).cmp(&(&right.0, &right.1)));
    let mut body_items = Vec::new();
    for (day, _, target, facet_title, face) in body {
        let reference = crate::dispatch::activity_reference(principal, snapshot, target.clone())
            .map_err(|_| ToolError::ReferenceNotFound)?;
        let mut item = crate::tools::activities::body_activity(
            &face,
            &facet_title,
            &day,
            reference,
            &zone_str,
        );
        crate::journal_links::activity(
            journal,
            &mut item,
            &target.facet_dir,
            &target.day,
            &target.record_identity,
        );
        body_items.push(item);
    }

    let value = json!({
        "week": {"start": start_day, "end": end_day},
        "intro": intro,
        "days": days,
        "memories": memories,
        "said": said,
        "previous": previous,
        "next": next,
        "activities": activities,
        "activities_total": activities_total,
    });
    // Only a week with body faces carries the key, so a journal without body
    // data answers exactly as before.
    let mut value = value;
    if !saved.failed.is_empty() {
        value["week_note"] = json!(ToolError::FileUnreadable.agent_message());
    }
    let today_day = solstone_core_time::day_key(now.date());
    let clamped_exp_end = if end_day < today_day {
        &end_day
    } else {
        &today_day
    };
    let experiences = crate::experiences::collect_range_experiences(
        journal,
        principal,
        snapshot,
        &facets,
        &start_day,
        clamped_exp_end,
    );
    if !experiences.is_empty() {
        value["experiences"] = Value::Array(experiences);
    }
    if !body_items.is_empty() {
        value["body"] = Value::Array(body_items);
    }
    if body_withheld {
        value["body_note"] = json!(crate::body_source::BODY_NOT_GRANTED);
    }
    if include.contains(&AdmittedCategory::Places)
        && let Some(precision) = snapshot.places_precision()
    {
        value["places_precision"] = json!(precision.wire_value());
        let today = solstone_core_time::day_key(now.date());
        if let Some(roster) = crate::places_view::build_places_roster(
            journal,
            Some(&start_day),
            Some(&end_day),
            &today,
            precision,
            None,
            None,
        ) {
            value["places"] = Value::Array(roster.items);
            if roster.truncated {
                value["places_truncated"] = Value::Bool(true);
            }
        }
    }
    if collect_entities {
        let today = solstone_core_time::day_key(now.date());
        let clamped_end = if end_day < today { &end_day } else { &today };
        let facet_pairs: Vec<(String, String)> = facets
            .iter()
            .map(|(id, dir, _)| (id.clone(), dir.clone()))
            .collect();
        let owner_ref = owner.as_ref().expect("owner loaded when collect_entities");
        let people_summary = crate::people_view::build_people_range_summary(
            journal,
            principal,
            snapshot,
            &facet_pairs,
            &start_day,
            clamped_end,
            owner_ref,
            &mut photo_cache,
        )?;
        windows.extend(people_summary.targets);
        value["people"] = Value::Array(people_summary.people);
        if people_summary.people_truncated {
            value["people_truncated"] = Value::Bool(true);
        }
        value["co_occurrence"] = Value::Array(people_summary.co_occurrence);
        if people_summary.co_occurrence_truncated {
            value["co_occurrence_truncated"] = Value::Bool(true);
        }
    }
    if let Some(roster) = photos_roster {
        attach_photos_roster(&mut value, roster);
    }

    Ok(WeekRead {
        value,
        count: 1,
        targets: targets.into_iter().chain(windows).collect(),
    })
}

#[derive(Default)]
struct SavedDays {
    states: BTreeMap<String, String>,
    sources: BTreeMap<String, String>,
    said: BTreeMap<String, Vec<TrustedSaid>>,
    failed: BTreeSet<Date>,
}

/// Select a single original per date before applying live omissions and
/// speech access. A hidden entry never causes another original to be tried.
fn saved_days(
    journal: &Path,
    snapshot: &ConnectionReadSnapshot,
    dates: &[Date],
    first: jiff::civil::Weekday,
) -> SavedDays {
    let mut saved = SavedDays::default();
    let (Some(from), Some(to)) = (dates.first(), dates.last()) else {
        return saved;
    };
    let (from, to) = (day_key(*from), day_key(*to));
    let includes = |key: &String| key >= &from && key <= &to;
    let left_out = read_left_out(journal);
    let mut speech = None;
    for start in dates
        .iter()
        .map(|&date| week_start(date, first))
        .collect::<BTreeSet<_>>()
    {
        let mut page = match calendar_week(journal, start) {
            WeekJudgment::Page(page) => page,
            WeekJudgment::Absent => continue,
            _ => {
                saved.failed.insert(start);
                continue;
            }
        };
        hide_pending_pages(journal, &mut page);
        for day in page.unavailable_days.into_iter().filter(includes) {
            saved.states.insert(day, "unreadable".into());
        }
        for cell in page.days.into_iter().filter(|cell| includes(&cell.day)) {
            let key = cell
                .memory_id
                .as_ref()
                .and_then(|id| page.memories.iter().find(|m| &m.id == id))
                .map(|m| m.key.as_str());
            let state = agent_day_state(&cell.state, key, &left_out);
            saved.sources.insert(cell.day.clone(), cell.page_start);
            saved.states.insert(cell.day, state.to_owned());
        }
        if let Said::Entries(entries) = page.said {
            for entry in entries {
                if includes(&entry.day)
                    && week_entry_visible(&entry.key, &left_out)
                    && speech
                        .get_or_insert_with(|| WeekSpeech::new(journal, snapshot))
                        .shows(&entry)
                {
                    saved.said.entry(entry.day.clone()).or_default().push(entry);
                }
            }
        }
    }
    saved
}

/// Recheck a weekly quote against the admitted activity and its live speech.
/// Stored coordinates only narrow the comparison and are never opened as paths.
struct WeekSpeech<'a> {
    journal: &'a Path,
    snapshot: &'a ConnectionReadSnapshot,
    voices: Option<solstone_core_transcripts::VoiceNames>,
    hides: crate::body_source::BodyHides,
}

impl<'a> WeekSpeech<'a> {
    fn new(journal: &'a Path, snapshot: &'a ConnectionReadSnapshot) -> Self {
        Self {
            journal,
            snapshot,
            voices: solstone_core_talent_runtime::voice_names(journal),
            hides: crate::body_source::BodyHides::read(journal),
        }
    }

    fn shows(&self, entry: &TrustedSaid) -> bool {
        let Some(voices) = self.voices.as_ref() else {
            return false;
        };
        if !self
            .snapshot
            .categories
            .contains(&AdmittedCategory::Transcripts)
            || entry.evidence == SaidEvidence::Unreadable
        {
            return false;
        }
        let Some((facet, day, id)) = parse_said_uri(&entry.uri) else {
            return false;
        };
        let lines = self.activity_speech(facet, day, id, voices);
        entry.supported_by(&lines)
    }
    fn activity_speech(
        &self,
        facet: &str,
        day: &str,
        id: &str,
        voices: &solstone_core_transcripts::VoiceNames,
    ) -> Vec<solstone_core_transcripts::OwnerVoiceSentence> {
        let Some(activity) =
            crate::may_see::activity_at(self.journal, self.snapshot, facet, day, id, None)
        else {
            return vec![];
        };
        let crate::may_see::SeenRecord::Activity(record) = activity.record else {
            return vec![];
        };
        let mut lines = Vec::new();
        for seg in crate::segment_links::activity_segment_candidates(
            self.journal,
            &activity.place.rel_path,
            &record,
        ) {
            let Ok(identity) = seg.record_identity() else {
                continue;
            };
            let released = || {
                crate::source_release::check_segment_transcript_release(
                    self.journal,
                    day,
                    identity.stream,
                    identity.name,
                )
            };
            if !released()
                || crate::may_see::segment_shown(
                    self.journal,
                    self.snapshot,
                    &self.hides,
                    None,
                    day,
                    identity.stream,
                    identity.name,
                    &seg,
                )
                .is_none()
            {
                continue;
            }
            if let Some(sentences) = solstone_core_transcripts::bounded_owner_voice_sentences(
                self.journal,
                seg.path(),
                voices,
                crate::activity_admit::ACTIVITY_SOURCE_BUDGET as usize,
            ) && released()
            {
                lines.extend(sentences);
            }
        }
        if crate::source_release::check_indexed_source_release(
            self.journal,
            &activity.place.rel_path,
        ) {
            lines
        } else {
            Vec::new()
        }
    }
}

fn format_memory_text(title: &str, start: Option<&str>, end: Option<&str>) -> String {
    match (start, end) {
        (Some(s), Some(e)) => format!("{title} ({s} - {e})"),
        (Some(s), None) => format!("{title} ({s})"),
        _ => title.to_owned(),
    }
}

fn parse_said_uri(uri: &str) -> Option<(&str, &str, &str)> {
    let (facet, rest) = uri
        .strip_prefix("sol://facets/")
        .and_then(|uri| uri.split_once("/activities/"))?;
    let (day, id) = rest.split_once('#')?;
    Some((facet, day, id))
}

fn attach_photos_roster(value: &mut Value, roster: crate::dispatch::WeekPhotoRoster) {
    if let Some(note) = roster.error_note {
        value["photos_note"] = json!(note);
        return;
    }
    value["photos"] = Value::Array(roster.items);
    value["photos_total"] = json!(roster.total);
    if roster.truncated {
        value["photos_truncated"] = Value::Bool(true);
    }
    if roster.count_is_lower_bound {
        value["photos_count_is_lower_bound"] = Value::Bool(true);
    }
}

fn prefetch_kind_summaries(
    journal: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    day_keys: &[String],
    include: &BTreeSet<AdmittedCategory>,
) -> BTreeMap<AdmittedCategory, crate::dispatch::WeekKindSummaries> {
    let mut prefetched = BTreeMap::new();
    let (Some(first_day), Some(last_day)) = (day_keys.first(), day_keys.last()) else {
        return prefetched;
    };
    for &kind in include {
        if matches!(
            kind,
            AdmittedCategory::Body | AdmittedCategory::Places | AdmittedCategory::Entities
        ) || !snapshot.categories.contains(&kind)
        {
            continue;
        }
        prefetched.insert(
            kind,
            crate::dispatch::week_kind_summaries_range(
                journal, principal, snapshot, first_day, last_day, kind,
            ),
        );
    }
    prefetched
}

#[allow(clippy::too_many_arguments)]
fn build_day_summary(
    snapshot: &ConnectionReadSnapshot,
    day: &str,
    include: &BTreeSet<AdmittedCategory>,
    body_days: &mut BTreeMap<String, Value>,
    body_summary_note: Option<&'static str>,
    places: &mut BTreeMap<String, Value>,
    places_note: Option<&'static str>,
    people: BTreeSet<String>,
    kind_summaries: &mut BTreeMap<AdmittedCategory, crate::dispatch::WeekKindSummaries>,
) -> (Map<String, Value>, Vec<String>) {
    let mut summary = Map::new();
    let mut targets = Vec::new();
    for &kind in include {
        let value = if !snapshot.categories.contains(&kind) {
            json!({"note": if kind == AdmittedCategory::Body {
                crate::body_source::BODY_NOT_GRANTED.to_owned()
            } else {
                crate::dispatch::kind_refusal(kind)
            }})
        } else {
            match kind {
                AdmittedCategory::Body => {
                    let mut read = body_days.remove(day).unwrap_or_else(|| json!({}));
                    // Beside what did read, that some of it didn't.
                    if let Some(note) = body_summary_note {
                        read["note"] = json!(note);
                    }
                    read
                }
                AdmittedCategory::Places => {
                    if let Some(note) = places_note {
                        json!({"note": note})
                    } else if let Some(day_places) = places.remove(day) {
                        targets.push(format!("location:{day}"));
                        day_places
                    } else {
                        json!({"items": []})
                    }
                }
                AdmittedCategory::Entities => {
                    let limit = crate::people_view::MAX_WEEK_DAY_ENTITIES;
                    let mut entry = json!({
                        "count": people.len(),
                        "people": people.iter().take(limit).cloned().collect::<Vec<_>>(),
                    });
                    if people.len() > limit {
                        entry["more"] = json!(true);
                    }
                    entry
                }
                _ => {
                    let (value, kind_targets) = kind_summaries
                        .get_mut(&kind)
                        .expect("admitted index-backed summary kind prefetched")
                        .take_day(day);
                    targets.extend(kind_targets);
                    value
                }
            }
        };
        summary.insert(kind.as_str().to_owned(), value);
    }
    (summary, targets)
}

struct DayActivitiesSummary {
    memory: Option<String>,
    activities_total: usize,
    admitted_titles: BTreeMap<(String, String), String>,
    people: BTreeSet<String>,
}

fn summarize_day_activities(
    journal: &Path,
    snapshot: &ConnectionReadSnapshot,
    facets: &[(String, String)],
    day_str: &str,
    owner: Option<&crate::people_view::OwnerIdentity>,
    entity_resolver: &mut crate::tools::activities::ActivityEntityResolver<'_>,
) -> Result<DayActivitiesSummary, ToolError> {
    struct DayCollected {
        record: Map<String, Value>,
        facet_dir: String,
        day: String,
        duration: u64,
        sort_key: (String, String, i64, String),
        copies: Vec<(String, Map<String, Value>)>,
    }

    let mut collected = Vec::new();
    let mut admitted_titles = BTreeMap::new();
    for (f_id, f_dir) in facets {
        let rel_path = format!("facets/{f_dir}/activities/{day_str}.jsonl");
        let day_file_bytes =
            crate::activity_admit::read_contained_source(journal, &rel_path).unwrap_or_default();
        if day_file_bytes.is_empty() {
            let rows = solstone_core_facets::read_activity_records_strict(journal, f_dir, day_str)
                .map_err(|_| ToolError::FileUnreadable)?;
            if !rows.is_empty() {
                return Err(ToolError::FileUnreadable);
            }
            continue;
        }
        let rows = solstone_core_facets::read_activity_records_strict(journal, f_dir, day_str)
            .map_err(|_| ToolError::FileUnreadable)?;
        let judged = crate::may_see::ActivityDay::new(journal, snapshot, f_dir, day_str, &rows);
        for row in rows {
            if judged.shows(&row) != crate::may_see::Shown::Yes
                || solstone_core_facets::is_body_record(&row)
            {
                continue;
            }
            if let Some(id) = row.get("id").and_then(Value::as_str) {
                admitted_titles.insert(
                    (f_dir.clone(), id.to_owned()),
                    crate::tools::activities::activity_title(&row),
                );
            }
            let (_, _, dur) = crate::tools::activities::activity_times_and_duration(&row);
            let sort_key = crate::tools::activities::sort_activity_key(day_str, f_id, &row);
            collected.push(DayCollected {
                record: row,
                facet_dir: f_dir.clone(),
                day: day_str.to_owned(),
                duration: dur.unwrap_or(0),
                sort_key,
                copies: Vec::new(),
            });
        }
    }

    collected.sort_by(|a, b| a.sort_key.cmp(&b.sort_key));
    let merged: Vec<DayCollected> = solstone_core_facets::merge_moment_copies(
        collected,
        |item| item.day.as_str(),
        |item| &item.record,
    )
    .into_iter()
    .map(|moment| {
        let mut primary = moment.primary;
        for copy in moment.copies {
            primary.copies.push((copy.facet_dir, copy.record));
        }
        primary
    })
    .collect();

    let mut people = BTreeSet::new();
    if let Some(owner) = owner {
        for row in &merged {
            let found = crate::tools::activities::activity_people_in_context(
                crate::tools::activities::facet_records(&row.facet_dir, &row.record, &row.copies),
                None,
                None,
                None,
                Some(owner),
            );
            people.extend(found.participants.into_iter().chain(found.heard));
        }
    }

    let activities_total = merged.len();
    let mut groups: BTreeMap<String, Vec<DayCollected>> = BTreeMap::new();
    for item in merged {
        let k = group_key_for_record(&item.record);
        groups.entry(k).or_default().push(item);
    }

    struct BestActivity {
        duration: u64,
        people_count: usize,
        earliest_sort_key: (String, String, i64, String),
        record: Map<String, Value>,
    }

    let mut best: Option<BestActivity> = None;
    for (_, mut items) in groups {
        let duration: u64 = items.iter().map(|it| it.duration).sum();
        let people_count = items
            .iter()
            .map(|it| {
                let found = crate::tools::activities::activity_people_in_context(
                    crate::tools::activities::facet_records(&it.facet_dir, &it.record, &it.copies),
                    None,
                    None,
                    None,
                    owner,
                );
                let entities = entity_resolver.resolve_moment(
                    &it.day,
                    std::iter::once((it.facet_dir.as_str(), &it.record))
                        .chain(it.copies.iter().map(|(dir, rec)| (dir.as_str(), rec))),
                );
                entities
                    .len()
                    .max(found.participants.len() + found.heard.len())
            })
            .max()
            .unwrap_or(0);
        items.sort_by(|a, b| a.sort_key.cmp(&b.sort_key));
        let earliest_sort_key = items[0].sort_key.clone();
        let representative = items.remove(0).record;
        let is_better = match &best {
            None => true,
            Some(current) => (duration, people_count)
                .cmp(&(current.duration, current.people_count))
                .then_with(|| current.earliest_sort_key.cmp(&earliest_sort_key))
                .is_gt(),
        };
        if is_better {
            best = Some(BestActivity {
                duration,
                people_count,
                earliest_sort_key,
                record: representative,
            });
        }
    }

    let memory = best.map(|best| {
        let title = crate::tools::activities::activity_title(&best.record);
        let (start, end, _) = crate::tools::activities::activity_times_and_duration(&best.record);
        format_memory_text(&title, start.as_deref(), end.as_deref())
    });

    Ok(DayActivitiesSummary {
        memory,
        activities_total,
        admitted_titles,
        people,
    })
}

#[allow(clippy::too_many_arguments)]
#[derive(Clone, Copy)]
pub(crate) struct RangePage {
    pub(crate) max_days: usize,
    pub(crate) max_bytes: usize,
    /// Each row is only the day, its link and the body held for it; days with
    /// none are left out, and no memory, quote or experience is read.
    pub(crate) compact: bool,
}

#[cfg(test)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn project_range_with_limits(
    journal: &Path,
    day_from: &str,
    day_to: &str,
    cursor: Option<&str>,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    include: &BTreeSet<AdmittedCategory>,
    max_days: usize,
    max_bytes: usize,
) -> Result<WeekRead, ToolError> {
    project_range(
        journal,
        day_from,
        day_to,
        cursor,
        principal,
        snapshot,
        include,
        RangePage {
            max_days,
            max_bytes,
            compact: false,
        },
    )
}

fn compact_people(
    journal: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    from: &str,
    requested_end: &str,
    visible_end: Option<&str>,
    max_bytes: usize,
) -> Result<WeekRead, ToolError> {
    let mut value = json!({"range":{"start":from,"end":visible_end.unwrap_or(requested_end)},"next_cursor":null});
    for kind in [AdmittedCategory::Entities, AdmittedCategory::Facets] {
        if !snapshot.categories.contains(&kind) {
            value["unavailable_kind"] = json!(category_token(&kind));
            return Ok(WeekRead {
                value,
                count: 0,
                targets: vec![],
            });
        }
    }
    let Some(to) = visible_end else {
        value["people"] = json!([]);
        value["co_occurrence"] = json!([]);
        return Ok(WeekRead {
            value,
            count: 0,
            targets: Vec::new(),
        });
    };
    let facets = available_facets(journal, snapshot)
        .map_err(|_| ToolError::FileUnreadable)?
        .into_iter()
        .map(|(id, dir, _)| (id, dir))
        .collect::<Vec<_>>();
    let mut summary = crate::people_view::build_people_range_summary(
        journal,
        principal,
        snapshot,
        &facets,
        from,
        to,
        &crate::people_view::OwnerIdentity::load(journal),
        &mut BTreeMap::new(),
    )?;
    // Budget the envelope with both flags before allocating space to ranked rows.
    value["people"] = json!([]);
    value["co_occurrence"] = json!([]);
    value["people_truncated"] = json!(true);
    value["co_occurrence_truncated"] = json!(true);
    let mut remaining = max_bytes.saturating_sub(value.to_string().len());
    let length = summary
        .people
        .iter()
        .take_while(|row| super::take_json_row(row, &mut remaining))
        .count();
    summary.people_truncated |= length < summary.people.len();
    summary.people.truncate(length);
    let ids: BTreeSet<_> = summary
        .people
        .iter()
        .filter_map(|p| p["id"].as_str())
        .collect();
    let initial_edges = summary.co_occurrence.len();
    summary.co_occurrence.retain(|edge| {
        ["a", "b"]
            .iter()
            .all(|key| edge[*key].as_str().is_some_and(|id| ids.contains(id)))
    });
    let edges = summary
        .co_occurrence
        .iter()
        .take_while(|row| super::take_json_row(row, &mut remaining))
        .count();
    summary.co_occurrence_truncated |= edges < initial_edges;
    summary.co_occurrence.truncate(edges);
    value["people"] = Value::Array(summary.people);
    value["co_occurrence"] = Value::Array(summary.co_occurrence);
    let object = value.as_object_mut().expect("roster is an object");
    if !summary.people_truncated {
        object.remove("people_truncated");
    }
    if !summary.co_occurrence_truncated {
        object.remove("co_occurrence_truncated");
    }
    Ok(WeekRead {
        value,
        count: length,
        targets: summary.targets,
    })
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn project_range(
    journal: &Path,
    day_from: &str,
    day_to: &str,
    cursor: Option<&str>,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    include: &BTreeSet<AdmittedCategory>,
    page: RangePage,
) -> Result<WeekRead, ToolError> {
    let RangePage {
        max_days,
        max_bytes,
        compact,
    } = page;
    let (Some(start_date), Some(end_date)) = (week_day(day_from), week_day(day_to)) else {
        return Err(ToolError::InvalidInput);
    };
    let include_tokens: Vec<String> = include
        .iter()
        .map(|kind| category_token(kind).to_owned())
        .collect();

    // Validate the cursor before clamping against today so a tampered,
    // foreign or mismatched cursor is always refused.
    let (cursor_next_date, calendar_start) = if let Some(token) = cursor {
        let ReferenceTarget::WeekRange(c) = codec()
            .resolve(
                token,
                ReferenceKind::WeekRange,
                principal.connection,
                snapshot.generation,
            )
            .map_err(|_| ToolError::ReferenceNotFound)?
        else {
            return Err(ToolError::ReferenceNotFound);
        };
        if c.day_from != day_from
            || c.day_to != day_to
            || c.include != include_tokens
            || c.compact != compact
        {
            return Err(ToolError::ReferenceNotFound);
        }
        let Some(next_date) = week_day(&c.next_day) else {
            return Err(ToolError::ReferenceNotFound);
        };
        if next_date < start_date || next_date > end_date {
            return Err(ToolError::ReferenceNotFound);
        }
        (Some(next_date), c.calendar_start)
    } else if compact {
        (None, start_date)
    } else {
        (None, week_start(start_date, owner_week_start(journal)))
    };

    let owner_zone = solstone_core_journal_config::owner_zone(journal);
    let today = jiff::Timestamp::now().to_zoned_datetime(owner_zone).date();
    if compact && include.contains(&AdmittedCategory::Entities) {
        let end = solstone_core_time::day_key(end_date.min(today));
        return compact_people(
            journal,
            principal,
            snapshot,
            day_from,
            day_to,
            (start_date <= today).then_some(end.as_str()),
            max_bytes,
        );
    }
    if start_date > today {
        return Ok(WeekRead {
            value: json!({
                "range": {"start": day_from, "end": day_to},
                "days": [],
                "next_cursor": Value::Null,
            }),
            count: 0,
            targets: Vec::new(),
        });
    }

    let effective_end = end_date.min(today);
    let effective_end_day = solstone_core_time::day_key(effective_end);
    let page_start = cursor_next_date.unwrap_or(start_date);
    if page_start > effective_end {
        return Ok(WeekRead {
            value: json!({
                "range": {"start": day_from, "end": effective_end_day},
                "days": [],
                "next_cursor": Value::Null,
            }),
            count: 0,
            targets: Vec::new(),
        });
    }

    let mut candidate_dates = Vec::new();
    let mut current = page_start;
    while current <= effective_end && candidate_dates.len() < max_days {
        candidate_dates.push(current);
        let Ok(next) = current.tomorrow() else {
            break;
        };
        current = next;
    }

    let candidate_day_keys: Vec<String> = candidate_dates.iter().copied().map(day_key).collect();
    let first = calendar_start.weekday();
    let saved = if compact {
        SavedDays::default()
    } else {
        saved_days(journal, snapshot, &candidate_dates, first)
    };

    let available_range =
        available_facets(journal, snapshot).map_err(|_| ToolError::FileUnreadable)?;
    let facets_with_titles: Vec<(String, String, String)> = available_range
        .iter()
        .map(|(id, dir, decl)| {
            let title = decl
                .as_ref()
                .filter(|d| !d.title.is_empty())
                .map(|d| d.title.clone())
                .unwrap_or_else(|| dir.clone());
            (id.clone(), dir.clone(), title)
        })
        .collect();
    let facets: Vec<(String, String)> = available_range
        .into_iter()
        .map(|(id, dir, _)| (id, dir))
        .collect();
    let collect_entities = include.contains(&AdmittedCategory::Entities)
        && snapshot.categories.contains(&AdmittedCategory::Entities);
    let owner = Some(crate::people_view::OwnerIdentity::load(journal));

    let mut body_days = BTreeMap::new();
    let mut body_targets = Vec::new();
    let mut body_totals: Option<Vec<Value>> = None;
    let mut body_summary_note = None;
    if !candidate_day_keys.is_empty()
        && include.contains(&AdmittedCategory::Body)
        && snapshot.categories.contains(&AdmittedCategory::Body)
    {
        let mut unread = false;
        if cursor.is_none() {
            match crate::body_source::range_totals(
                journal,
                snapshot,
                day_from,
                &effective_end_day,
                &candidate_day_keys,
                &mut unread,
            ) {
                Ok(summary) => {
                    body_days = summary.days;
                    body_totals = Some(summary.totals);
                    body_targets = summary.targets;
                }
                Err(_) => unread = true,
            }
        } else {
            match crate::body_source::week_totals(
                journal,
                snapshot,
                &candidate_day_keys,
                &mut unread,
            ) {
                Ok((totals, targets)) => {
                    body_days = totals;
                    body_targets = targets;
                }
                Err(_) => unread = true,
            }
        }
        body_summary_note = unread.then(|| ToolError::FileUnreadable.agent_message());
    }
    let compact_places_mode = compact && include.contains(&AdmittedCategory::Places);
    let mut places = BTreeMap::new();
    let mut places_note = None;
    let places_precision = if include.contains(&AdmittedCategory::Places) {
        snapshot.places_precision()
    } else {
        None
    };
    if !candidate_day_keys.is_empty()
        && let Some(precision) = places_precision
    {
        let loaded = if compact_places_mode {
            week_compact_places_summaries(journal, &candidate_day_keys)
        } else {
            week_places_summaries(journal, principal, snapshot, &candidate_day_keys, precision)
        };
        match loaded {
            Some(summaries) => places = summaries,
            None => places_note = Some(ToolError::FileUnreadable.agent_message()),
        }
    }
    let places_roster = if cursor.is_none()
        && let Some(precision) = places_precision
    {
        let today_key = solstone_core_time::day_key(today);
        let built = if compact_places_mode {
            let roster_budget = crate::places_view::MAX_COMPACT_PLACES_ROSTER_BYTES
                .min(max_bytes.saturating_mul(3) / 4);
            crate::places_view::build_places_roster_with_days(
                journal,
                Some(day_from),
                Some(&effective_end_day),
                &today_key,
                precision,
                roster_budget,
            )
        } else {
            crate::places_view::build_places_roster(
                journal,
                Some(day_from),
                Some(&effective_end_day),
                &today_key,
                precision,
                None,
                None,
            )
        };
        if compact_places_mode && built.is_none() && places_note.is_none() {
            places_note = Some(ToolError::FileUnreadable.agent_message());
        }
        built
    } else {
        None
    };
    let people_summary = if cursor.is_none() && collect_entities {
        let mut photo_cache = BTreeMap::new();
        let owner_ref = owner.as_ref().expect("owner loaded when collect_entities");
        Some(crate::people_view::build_people_range_summary(
            journal,
            principal,
            snapshot,
            &facets,
            day_from,
            &effective_end_day,
            owner_ref,
            &mut photo_cache,
        )?)
    } else {
        None
    };
    let mut kind_summaries =
        prefetch_kind_summaries(journal, principal, snapshot, &candidate_day_keys, include);

    let mut days = Vec::new();
    let mut served_weeks = BTreeSet::new();
    let mut week_failed = false;
    let mut extra_targets = Vec::new();
    let existing_roster_bytes: usize = places_roster
        .as_ref()
        .and_then(|roster| serde_json::to_string(&roster.items).ok())
        .map_or(0, |s| s.len())
        .saturating_add(people_summary.as_ref().map_or(0, |summary| {
            let p_bytes = serde_json::to_string(&summary.people).map_or(0, |s| s.len());
            let c_bytes = serde_json::to_string(&summary.co_occurrence).map_or(0, |s| s.len());
            p_bytes.saturating_add(c_bytes)
        }))
        .saturating_add(
            body_totals
                .as_ref()
                .and_then(|totals| serde_json::to_string(totals).ok())
                .map_or(0, |s| s.len()),
        );
    let photos_roster = if cursor.is_none()
        && include.contains(&AdmittedCategory::Photos)
        && snapshot.categories.contains(&AdmittedCategory::Photos)
    {
        const MIN_DAYS_HEADROOM: usize = 8 * 1024;
        let days_headroom = MIN_DAYS_HEADROOM.min(max_bytes / 4);
        let photo_byte_budget = crate::dispatch::MAX_ROSTER_PHOTOS_BYTES.min(
            max_bytes
                .saturating_sub(existing_roster_bytes)
                .saturating_sub(days_headroom),
        );
        let remainder_from = candidate_dates
            .last()
            .copied()
            .filter(|&last| last < effective_end)
            .and_then(|last| last.tomorrow().ok())
            .map(solstone_core_time::day_key);
        Some(
            kind_summaries
                .get(&AdmittedCategory::Photos)
                .map(|summary| {
                    summary.build_photos_roster(
                        journal,
                        principal,
                        snapshot,
                        remainder_from.as_deref(),
                        &effective_end_day,
                        crate::dispatch::MAX_ROSTER_PHOTOS,
                        photo_byte_budget,
                    )
                })
                .unwrap_or_else(|| crate::dispatch::WeekPhotoRoster {
                    items: Vec::new(),
                    total: 0,
                    truncated: false,
                    count_is_lower_bound: false,
                    targets: Vec::new(),
                    error_note: None,
                }),
        )
    } else {
        None
    };
    let mut page_bytes: usize = existing_roster_bytes.saturating_add(
        photos_roster
            .as_ref()
            .and_then(|roster| serde_json::to_string(&roster.items).ok())
            .map_or(0, |s| s.len()),
    );
    let mut last_served_day: Option<String> = None;
    let mut resume_date: Option<Date> = None;
    let mut entity_resolver =
        crate::tools::activities::ActivityEntityResolver::new(journal, snapshot)
            .sharing(owner.as_ref());

    for &date in &candidate_dates {
        let day_str = solstone_core_time::day_key(date);
        if compact {
            if compact_places_mode {
                let Some(Value::Object(day_places)) = places.remove(&day_str) else {
                    last_served_day = Some(day_str);
                    continue;
                };
                let mut cell = json!({"day": day_str});
                crate::journal_links::attach(
                    journal,
                    &mut cell,
                    solstone_core_journal_link::Place::Day {
                        day: day_str.clone(),
                    },
                );
                if let Some(cell_map) = cell.as_object_mut() {
                    for (key, val) in day_places {
                        cell_map.insert(key, val);
                    }
                }
                let row_bytes = serde_json::to_string(&cell).map_or(0, |s| s.len()) + 1;
                if !days.is_empty() && page_bytes.saturating_add(row_bytes) > max_bytes {
                    resume_date = Some(date);
                    break;
                }
                page_bytes = page_bytes.saturating_add(row_bytes);
                extra_targets.push(format!("location:{day_str}"));
                last_served_day = Some(day_str);
                days.push(cell);
                continue;
            }
            let Some(body) = body_days
                .remove(&day_str)
                .filter(|body| body.as_object().is_some_and(|body| !body.is_empty()))
            else {
                last_served_day = Some(day_str);
                continue;
            };
            let mut cell = json!({"day": day_str});
            crate::journal_links::attach(
                journal,
                &mut cell,
                solstone_core_journal_link::Place::Day {
                    day: day_str.clone(),
                },
            );
            cell["body"] = body;
            let row_bytes = serde_json::to_string(&cell).map_or(0, |s| s.len()) + 1;
            if !days.is_empty() && page_bytes.saturating_add(row_bytes) > max_bytes {
                resume_date = Some(date);
                break;
            }
            page_bytes = page_bytes.saturating_add(row_bytes);
            last_served_day = Some(day_str);
            days.push(cell);
            continue;
        }
        let summary_activities = summarize_day_activities(
            journal,
            snapshot,
            &facets,
            &day_str,
            owner.as_ref(),
            &mut entity_resolver,
        )?;

        let mut cell = json!({"day": day_str});
        if let Some(state) = saved.states.get(&day_str) {
            cell["state"] = json!(state);
        }
        // A calendar cell is already admitted. Mint from its day alone:
        // testing source existence here would reveal withheld body days.
        crate::journal_links::attach(
            journal,
            &mut cell,
            solstone_core_journal_link::Place::Day {
                day: day_str.clone(),
            },
        );
        if let Some(mem_text) = summary_activities.memory {
            cell["memory"] = json!(mem_text);
        }
        cell["activities_total"] = json!(summary_activities.activities_total);

        if let Some(entries) = saved.said.get(&day_str)
            && !entries.is_empty()
        {
            let mut quotes = Vec::with_capacity(entries.len());
            for entry in entries {
                let mut quote = json!({"quote": entry.quote});
                if let Some((facet, qday, id)) = parse_said_uri(&entry.uri) {
                    if qday == day_str
                        && let Some(title) = summary_activities
                            .admitted_titles
                            .get(&(facet.to_owned(), id.to_owned()))
                    {
                        quote["activity"] = json!(title);
                    }
                    crate::journal_links::activity(journal, &mut quote, facet, qday, id);
                }
                quotes.push(quote);
            }
            cell["said"] = Value::Array(quotes);
        }

        let mut day_targets = Vec::new();
        if !include.is_empty() {
            let (summary, kind_targets) = build_day_summary(
                snapshot,
                &day_str,
                include,
                &mut body_days,
                body_summary_note,
                &mut places,
                places_note,
                summary_activities.people,
                &mut kind_summaries,
            );
            day_targets = kind_targets;
            cell["summary"] = Value::Object(summary);
        }

        let row_bytes = serde_json::to_string(&cell).map_or(0, |s| s.len()) + 1;
        if !days.is_empty() && page_bytes.saturating_add(row_bytes) > max_bytes {
            resume_date = Some(date);
            break;
        }
        page_bytes = page_bytes.saturating_add(row_bytes);
        let aligned = week_start(date, first);
        let key = day_key(aligned);
        let source = saved.sources.get(&day_str);
        if source != Some(&key) {
            served_weeks.insert(format!("calendar_week:{key}"));
        }
        if let Some(source) = source {
            served_weeks.insert(format!("week:{source}"));
        }
        week_failed |= saved.failed.contains(&aligned);
        last_served_day = Some(day_str);
        extra_targets.extend(day_targets);
        days.push(cell);
    }

    if resume_date.is_none()
        && let Some(&last_date) = candidate_dates.last()
        && last_date < effective_end
    {
        resume_date = last_date.tomorrow().ok().filter(|d| d <= &effective_end);
    }

    if body_totals.is_some() {
        // Page 1 rolled up the entire span, so audit every source read for it.
        extra_targets.extend(body_targets);
    } else if let Some(ref last) = last_served_day {
        for target in body_targets {
            if target.split('/').next().is_some_and(|d| d <= last.as_str()) {
                extra_targets.push(target);
            }
        }
    }

    let next_cursor = match resume_date {
        Some(next_date) => Some(
            codec()
                .mint(
                    principal.connection,
                    snapshot.generation,
                    ReferenceTarget::WeekRange(WeekRangeCursor {
                        calendar_start,
                        day_from: day_from.to_owned(),
                        day_to: day_to.to_owned(),
                        include: include_tokens,
                        next_day: solstone_core_time::day_key(next_date),
                        compact,
                    }),
                )
                .map_err(|_| ToolError::ReferenceNotFound)?,
        ),
        None => None,
    };

    let mut people_targets = Vec::new();
    if let Some(ref summary) = people_summary {
        people_targets.extend(summary.targets.iter().cloned());
    }
    if let Some(ref roster) = places_roster {
        let existing: BTreeSet<String> = extra_targets.iter().cloned().collect();
        for day in &roster.days_read {
            let target = format!("location:{day}");
            if !existing.contains(&target) {
                extra_targets.push(target);
            }
        }
    }
    if let Some(ref roster) = photos_roster {
        let existing: BTreeSet<String> = extra_targets.iter().cloned().collect();
        for target in &roster.targets {
            if !existing.contains(target) {
                extra_targets.push(target.clone());
            }
        }
    }
    let targets = served_weeks
        .into_iter()
        .chain(extra_targets)
        .chain(people_targets)
        .collect();
    let count = days.len();
    let range_experiences = if cursor.is_none() && !compact {
        crate::experiences::collect_range_experiences(
            journal,
            principal,
            snapshot,
            &facets_with_titles,
            day_from,
            &effective_end_day,
        )
    } else {
        Vec::new()
    };
    let mut value = json!({
        "range": {"start": day_from, "end": effective_end_day},
        "days": days,
        "next_cursor": next_cursor,
    });
    if week_failed {
        value["week_note"] = json!(ToolError::FileUnreadable.agent_message());
    }
    if !range_experiences.is_empty() {
        value["experiences"] = Value::Array(range_experiences);
    }
    if let Some(precision) = places_precision {
        value["places_precision"] = json!(precision.wire_value());
    }
    if let Some(roster) = places_roster {
        value["places"] = Value::Array(roster.items);
        if roster.truncated {
            value["places_truncated"] = Value::Bool(true);
        }
    }
    if let Some(totals) = body_totals {
        value["body_totals"] = Value::Array(totals);
    }
    if cursor.is_none()
        && include.contains(&AdmittedCategory::Body)
        && snapshot.categories.contains(&AdmittedCategory::Body)
        && let Some(note) = body_summary_note
    {
        value["body_totals_note"] = json!(note);
    }
    // Compact rows carry no per-day note, so say once why the series is empty.
    if compact {
        if compact_places_mode {
            if places_precision.is_none() {
                value["places_note"] =
                    json!(crate::dispatch::kind_refusal(AdmittedCategory::Places));
            } else if let Some(note) = places_note {
                value["places_note"] = json!(note);
            }
        } else if !snapshot.categories.contains(&AdmittedCategory::Body) {
            value["body_note"] = json!(crate::body_source::BODY_NOT_GRANTED);
        } else if let Some(note) = body_summary_note {
            value["body_note"] = json!(note);
        }
    }
    if let Some(summary) = people_summary {
        value["people"] = Value::Array(summary.people);
        if summary.people_truncated {
            value["people_truncated"] = Value::Bool(true);
        }
        value["co_occurrence"] = Value::Array(summary.co_occurrence);
        if summary.co_occurrence_truncated {
            value["co_occurrence_truncated"] = Value::Bool(true);
        }
    }
    if let Some(roster) = photos_roster {
        attach_photos_roster(&mut value, roster);
    }

    Ok(WeekRead {
        value,
        count,
        targets,
    })
}

fn week_places_summaries(
    journal: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    days: &[String],
    precision: solstone_core_format::content::kinds::PlacesPrecision,
) -> Option<BTreeMap<String, Value>> {
    let (store, views) = admitted_locations(journal, days)?;
    let mut out = BTreeMap::new();
    for day in views {
        let day_key = day.day.clone();
        let reference = codec()
            .mint(
                principal.connection,
                snapshot.generation,
                ReferenceTarget::LocationDay(LocationDayReference {
                    day: day_key.clone(),
                }),
            )
            .ok();
        if let Some(summary) =
            crate::places_view::build_week_day_places(&store, &day, precision, reference)
        {
            out.insert(day_key, summary);
        }
    }
    Some(out)
}

fn week_compact_places_summaries(
    journal: &Path,
    days: &[String],
) -> Option<BTreeMap<String, Value>> {
    let (store, views) = admitted_locations(journal, days)?;
    let mut out = BTreeMap::new();
    for day in views {
        let day_key = day.day.clone();
        if let Some(summary) = crate::places_view::build_compact_week_day_places(&store, &day) {
            out.insert(day_key, summary);
        }
    }
    Some(out)
}

/// Apply the map's live hide rules rather than serving a stale indexed place.
pub(crate) fn admitted_locations(
    journal: &Path,
    dates: &[String],
) -> Option<(
    solstone_core_location::places::PlaceStore,
    Vec<solstone_core_location::day::DayLocation>,
)> {
    use solstone_core_location::{day::Layout, places::PlaceStore};
    let store = PlaceStore::read_strict(journal).ok()?;
    let mut days = solstone_core_location::read_journal_days(journal, dates, &store).ok()?;
    let mut admitted = BTreeMap::new();
    for day in &mut days {
        day.entries.retain(|entry| {
            let sources = entry.sources();
            !sources.is_empty()
                && sources.iter().all(|source| {
                    let key = (
                        source.day.clone(),
                        source.stream.clone(),
                        source.segment.clone(),
                    );
                    *admitted.entry(key).or_insert_with(|| {
                        let path = match source.layout {
                            Layout::Direct => format!(
                                "chronicle/{}/{}/location.jsonl",
                                source.day, source.segment
                            ),
                            Layout::Named => format!(
                                "chronicle/{}/{}/{}/location.jsonl",
                                source.day, source.stream, source.segment
                            ),
                        };
                        crate::source_release::check_segment_transcript_release(
                            journal,
                            &source.day,
                            &source.stream,
                            &source.segment,
                        ) && crate::activity_admit::read_contained_source(journal, &path).is_some()
                    })
                })
        });
    }
    days.retain(|day| !day.entries.is_empty());
    Some((store, days))
}

fn location_documents(journal: &Path, days: &[String]) -> Option<BTreeMap<String, String>> {
    let (store, days) = admitted_locations(journal, days)?;
    Some(
        days.into_iter()
            .map(|day| {
                let text = solstone_core_location::projection::render_day_document(&day, &store);
                (day.day, text)
            })
            .collect(),
    )
}

pub(crate) fn location_document(journal: &Path, day: &str) -> Option<String> {
    location_documents(journal, &[day.to_owned()])?.remove(day)
}

pub(crate) fn activity_locations(
    journal: &Path,
    day: &str,
) -> Option<(
    solstone_core_location::places::PlaceStore,
    solstone_core_location::day::DayLocation,
)> {
    let (store, mut views) = admitted_locations(journal, &[day.to_owned()])?;
    Some((store, views.pop()?))
}

/// A week's rows are keyed on the name each activity is shown under, so the
/// same name on several days is one recurring row and two different meetings
/// are two rows.
fn group_key_for_record(record: &Map<String, Value>) -> String {
    crate::tools::activities::activity_title(record)
        .trim()
        .to_lowercase()
}

#[cfg(all(test, not(feature = "full-tests")))]
mod tests {
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::Path;

    use serde_json::{Value, json};
    use sha2::{Digest, Sha256};
    use solstone_core_format::content::week_left_out::left_out_bytes;
    use solstone_core_home::weekly::page_model;
    use solstone_core_mcp_audit::ToolName;

    use super::validate;
    use crate::activity::{ActivityQuery, RecordedOutcome, read_activity};
    use crate::dispatch::{
        DispatchError, DispatchPrincipal, McpProbeError, dispatch_authenticated_tool_call,
        run_mcp_probe,
    };
    use crate::jsonrpc::{ToolName as JsonTool, tool_result};
    use crate::permissions::{
        PermissionStore, ReadPermission, ReadScope, evaluate_connection_read,
    };
    use crate::registry::advertised_tools_list;
    use crate::tools::ToolError;

    const CONNECTION: &str = "bearer:week";
    const WHOLE_JOURNAL: &str =
        "this connection can read a week or date range only with access to the whole journal.";

    fn journal(prefix: &str) -> tempfile::TempDir {
        let root = tempfile::Builder::new()
            .prefix(prefix)
            .tempdir_in(crate::test_scratch())
            .unwrap();
        region(root.path(), "US");
        root
    }

    fn region(root: &Path, region: &str) {
        write_raw(
            root,
            "config/journal.json",
            &json!({"identity":{"region":region,"timezone":"UTC"}}).to_string(),
        );
    }

    fn grant(root: &Path, categories: &[&str], scope: ReadScope) {
        PermissionStore::open(root)
            .set_permission(
                CONNECTION,
                ReadPermission {
                    categories: categories
                        .iter()
                        .map(|category| (*category).to_owned())
                        .collect(),
                    scope,
                },
            )
            .unwrap();
    }

    fn owner_speech(root: &Path, day: &str, segment: &str, text: &str) {
        write_raw(
            root,
            "entities/owner/entity.json",
            &json!({"id":"owner","type":"Person","name":"Ari","is_principal":true}).to_string(),
        );
        let dir = format!("chronicle/{day}/mic/{segment}");
        write_raw(
            root,
            &format!("{dir}/audio.jsonl"),
            &json!({"sentence_id":1,"start":"00:00:01","speaker":1,"text":text}).to_string(),
        );
        write_raw(
            root,
            &format!("{dir}/talents/speaker_labels.json"),
            &json!({"labels":[{"sentence_id":1,"speaker":"owner","method":"user_confirmed"}]})
                .to_string(),
        );
    }

    fn whole(root: &Path) {
        grant(root, &["transcripts", "facets"], ReadScope::WholeJournal);
    }

    fn probe(root: &Path, arguments: Value) -> Result<Value, McpProbeError> {
        run_mcp_probe(root, CONNECTION, "get_week", &arguments)
    }

    fn dispatch_week(
        root: &Path,
        arguments: Value,
    ) -> Result<crate::dispatch::ToolOutput, DispatchError> {
        dispatch_authenticated_tool_call(
            root,
            DispatchPrincipal {
                connection: CONNECTION,
                agent_identity: CONNECTION,
            },
            JsonTool::GetWeek,
            Some(&arguments),
            jiff::Timestamp::now(),
        )
    }

    fn page(root: &Path) -> crate::activity::ActivityPage {
        read_activity(
            root,
            &ActivityQuery {
                limit: 10,
                ..ActivityQuery::default()
            },
        )
        .unwrap()
    }

    fn names(root: &Path) -> Vec<String> {
        let decision = evaluate_connection_read(root, CONNECTION);
        advertised_tools_list(root, &decision)["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|tool| {
                let expected_read_only = if cfg!(feature = "tiles-dev") {
                    !matches!(tool["name"].as_str(), Some("save_memory" | "edit_tile"))
                } else {
                    tool["name"] != "save_memory"
                };
                assert_eq!(tool["annotations"]["readOnlyHint"], expected_read_only);
                tool["name"].as_str().unwrap().to_owned()
            })
            .collect()
    }

    fn shift(sunday: &str, days: i64) -> String {
        let date = solstone_core_time::parse_day(sunday).unwrap();
        solstone_core_time::day_key(date + jiff::Span::new().days(days))
    }

    fn write_raw(root: &Path, relative: &str, body: &str) {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, body).unwrap();
    }

    #[derive(Clone, Copy)]
    struct Memory<'a> {
        id: &'a str,
        key: &'a str,
        day_offset: i64,
        text: &'a str,
        uri: &'a str,
        refs: &'a [&'a str],
    }

    fn document(sunday: &str, memories: &[Memory<'_>], said: &str) -> String {
        let end = shift(sunday, 6);
        let days = (0..7)
            .map(|offset| {
                let day = shift(sunday, offset);
                memories
                    .iter()
                    .find(|memory| memory.day_offset == offset)
                    .map(|memory| {
                        format!(
                            r#"{{"day":"{day}","state":"memory","memory_id":"{}"}}"#,
                            memory.id
                        )
                    })
                    .unwrap_or_else(|| format!(r#"{{"day":"{day}","state":"nothing_shared"}}"#))
            })
            .collect::<Vec<_>>()
            .join(",");
        let memories_json = memories
            .iter()
            .map(|memory| {
                let day = shift(sunday, memory.day_offset);
                let refs = memory
                    .refs
                    .iter()
                    .map(|reference| format!("\"{reference}\""))
                    .collect::<Vec<_>>()
                    .join(",");
                format!(
                    r#"{{"id":"{}","key":"{}","day":"{day}","text":"{}","source":{{"kind":"briefing","uri":"{}","briefing_day":"{day}","refs":[{refs}]}}}}"#,
                    memory.id, memory.key, memory.text, memory.uri
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        format!(
            r#"{{"version":1,"week":{{"start":"{sunday}","end":"{end}"}},"days":[{days}],"memories":[{memories_json}],"said":{said}}}"#
        )
    }

    fn said_item(id: &str, key: &str, day: &str, quote: &str, uri: &str) -> String {
        format!(
            r#"{{"id":"{id}","key":"{key}","day":"{day}","quote":"{quote}","source":{{"kind":"activity","uri":"{uri}"}}}}"#
        )
    }

    fn said_key(day: &str, facet: &str, record_id: &str, quote: &str) -> String {
        let hex = format!(
            "{:x}",
            Sha256::digest(format!("said\n{day}\n{facet}\n{record_id}\n{quote}").as_bytes())
        );
        hex[..16].to_owned()
    }

    fn write_left_out(root: &Path, keys: &[&str]) {
        let keys = keys
            .iter()
            .map(|key| (*key).to_owned())
            .collect::<BTreeSet<_>>();
        write_raw(
            root,
            "health/week-left-out.json",
            &String::from_utf8(left_out_bytes(&keys)).unwrap(),
        );
    }

    fn assert_unreadable(value: &Value) {
        let mut value = value.clone();
        assert_eq!(
            value.as_object_mut().unwrap().remove("week_note"),
            Some(json!(super::ToolError::FileUnreadable.agent_message()))
        );
        assert_closed(&value);
    }

    fn assert_closed(value: &Value) {
        let keys = value
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect::<BTreeSet<_>>();
        assert_eq!(
            keys,
            BTreeSet::from([
                "activities".to_owned(),
                "activities_total".to_owned(),
                "days".to_owned(),
                "intro".to_owned(),
                "memories".to_owned(),
                "next".to_owned(),
                "previous".to_owned(),
                "said".to_owned(),
                "week".to_owned(),
            ])
        );
        let week_keys = value["week"]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect::<BTreeSet<_>>();
        assert_eq!(
            week_keys,
            BTreeSet::from(["end".to_owned(), "start".to_owned()])
        );
        for day in value["days"].as_array().unwrap() {
            let mut day = day.clone();
            day.as_object_mut().unwrap().remove("link");
            assert_eq!(
                day.as_object()
                    .unwrap()
                    .keys()
                    .cloned()
                    .collect::<BTreeSet<_>>(),
                BTreeSet::from(["day".to_owned(), "state".to_owned()])
            );
        }
        for memory in value["memories"].as_array().unwrap() {
            assert_eq!(
                memory
                    .as_object()
                    .unwrap()
                    .keys()
                    .cloned()
                    .collect::<BTreeSet<_>>(),
                BTreeSet::from([
                    "day".to_owned(),
                    "refs".to_owned(),
                    "source".to_owned(),
                    "text".to_owned(),
                ])
            );
            assert!(memory["source"].is_string());
            assert!(memory["refs"].is_array());
        }
        for quote in value["said"].as_array().unwrap() {
            let mut quote = quote.clone();
            quote.as_object_mut().unwrap().remove("link");
            assert_eq!(
                quote
                    .as_object()
                    .unwrap()
                    .keys()
                    .cloned()
                    .collect::<BTreeSet<_>>(),
                BTreeSet::from(["day".to_owned(), "quote".to_owned(), "uri".to_owned()])
            );
        }
    }

    fn assert_matches_page(root: &Path, sunday: &str, value: &Value) {
        let model = page_model(root, sunday, 2026, &|_| false).unwrap();
        let cells = model["cells"].as_array().unwrap();
        let days = value["days"].as_array().unwrap();
        assert_eq!(days.len(), 7);
        for (cell, day) in cells.iter().zip(days) {
            assert_eq!(day["day"], cell["day"]);
            assert_eq!(day["state"], cell["state"]);
        }
        // The page steps by the owner's calendar. This names the saved weeks beside it.
        let saved = solstone_core_home::weekly::trusted_neighbors(root, sunday);
        assert_eq!(value["previous"].as_str(), saved.previous.as_deref());
        assert_eq!(value["next"].as_str(), saved.next.as_deref());
    }

    fn one_memory<'a>(text: &'a str, uri: &'a str) -> Memory<'a> {
        Memory {
            id: "m0",
            key: "memory-key",
            day_offset: 0,
            text,
            uri,
            refs: &["sol://chronicle/20260308/room/120000_1"],
        }
    }

    #[test]
    fn a_week_of_one_activity_type_keeps_each_activity() {
        let root = journal("solstone-week-one-type-");
        whole(root.path());
        write_raw(
            root.path(),
            "facets/work/facet.json",
            &json!({"id": "123e4567-e89b-42d3-a456-426614174000", "title": "Work", "description": "Work"}).to_string(),
        );
        let meeting = |id: &str, title: &str, seconds: u32| {
            format!(
                "{}\n",
                json!({
                    "id": id,
                    "activity": "meeting",
                    "title": title,
                    "created_at": 100,
                    "segments": [format!("090000_{seconds}")],
                })
            )
        };
        write_raw(
            root.path(),
            "facets/work/activities/20260308.jsonl",
            &(meeting("kickoff", "Launch kickoff", 300) + &meeting("review", "Design review", 200)),
        );
        write_raw(
            root.path(),
            "facets/work/activities/20260309.jsonl",
            &meeting("standup_1", "Team standup", 100),
        );
        write_raw(
            root.path(),
            "facets/work/activities/20260310.jsonl",
            &meeting("standup_2", " team STANDUP ", 100),
        );

        let value = probe(root.path(), json!({"week": "20260308"})).unwrap();
        let titles = value["activities"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["title"].as_str().unwrap())
            .collect::<Vec<_>>();
        // The same name on two days is one row, and it ranks first for recurring.
        assert_eq!(titles, ["Team standup", "Launch kickoff", "Design review"]);
        assert_eq!(value["activities_total"], 4);
        assert_eq!(value["memories"].as_array().unwrap().len(), 3);
        // Two of the three rows share a day, so they come from two days, not three.
        assert_eq!(value["intro"], "your week, a memory from each of 2 days.");
        // This week has no page, so it has no day states and no quotes, even
        // though three of its days hold activities.
        assert_eq!(value["days"], json!([]));
        assert_eq!(value["said"], json!([]));
        assert!(value["previous"].is_null());
        assert!(value["next"].is_null());
    }

    #[test]
    fn day_links_do_not_disclose_a_body_only_day_without_body_permission() {
        let root = journal("solstone-week-day-links-");
        whole(root.path());
        let days: Vec<_> = (8..=14)
            .map(|day| json!({"day": format!("202603{day:02}"), "state": "nothing_shared"}))
            .collect();
        write_raw(
            root.path(),
            "reflections/weekly/20260308.json",
            &json!({
                "version": 1, "week": {"start":"20260308", "end":"20260314"},
                "days": days, "memories": [], "said": [],
            })
            .to_string(),
        );
        let before = probe(root.path(), json!({"week":"20260308"})).unwrap();
        write_raw(
            root.path(),
            "chronicle/20260310/import.apple_health/090000_300/body.jsonl",
            "{}\n",
        );
        let after = probe(root.path(), json!({"week":"20260308"})).unwrap();
        assert_eq!(
            before["days"], after["days"],
            "a withheld source changes no day link"
        );
        for row in before["days"].as_array().unwrap() {
            let sealed = row["link"].as_str().unwrap().split_once('#').unwrap().1;
            assert_eq!(
                solstone_core_journal_link::open(root.path(), sealed),
                Ok(solstone_core_journal_link::Place::Day {
                    day: row["day"].as_str().unwrap().into()
                })
            );
        }
    }

    #[test]
    fn a_page_keeps_its_day_states_and_quotes() {
        let root = journal("solstone-week-page-states-");
        whole(root.path());
        let sunday = "20260308";
        write_raw(
            root.path(),
            "facets/work/facet.json",
            &json!({"id": "123e4567-e89b-42d3-a456-426614174000", "title": "Work", "description": "Work"}).to_string(),
        );
        write_raw(
            root.path(),
            "facets/work/activities/20260309.jsonl",
            &format!(
                "{}\n",
                json!({"id": "standup", "activity": "meeting", "title": "Team standup",
                    "created_at": 100, "segments": ["090000_300"]})
            ),
        );
        owner_speech(root.path(), "20260309", "090000_300", "the owner's words");
        let states = [
            r#"{"day":"20260308","state":"memory","memory_id":"m0"}"#,
            r#"{"day":"20260309","state":"not_ready"}"#,
            r#"{"day":"20260310","state":"nothing_shared"}"#,
            r#"{"day":"20260311","state":"unreadable"}"#,
            r#"{"day":"20260312","state":"not_ready"}"#,
            r#"{"day":"20260313","state":"nothing_shared"}"#,
            r#"{"day":"20260314","state":"nothing_shared"}"#,
        ]
        .join(",");
        let quote = said_item(
            "s0",
            "quote-key",
            "20260309",
            "the owner's words",
            "sol://facets/work/activities/20260309#standup",
        );
        let memory_json = r#"{"id":"m0","key":"memory-key","day":"20260308","text":"a memory","source":{"kind":"briefing","uri":"sol://chronicle/20260308/talents/morning_briefing","briefing_day":"20260308","refs":["sol://chronicle/20260308/room/120000_1"]}}"#;
        write_raw(
            root.path(),
            "reflections/weekly/20260308.json",
            &format!(
                r#"{{"version":1,"week":{{"start":"{sunday}","end":"20260314"}},"days":[{states}],"memories":[{memory_json}],"said":[{quote}]}}"#
            ),
        );

        let value = probe(root.path(), json!({"week": sunday})).unwrap();
        assert_closed(&value);
        // Day links name calendar cells, independent of their state or sources.
        let opens = |row: &Value| {
            solstone_core_journal_link::open(
                root.path(),
                row["link"].as_str().unwrap().split_once('#').unwrap().1,
            )
            .unwrap()
        };
        assert_eq!(
            opens(&value["days"][1]),
            solstone_core_journal_link::Place::Day {
                day: "20260309".into()
            }
        );
        assert_eq!(
            opens(&value["said"][0]),
            solstone_core_journal_link::Place::Activity {
                facet: "work".into(),
                day: "20260309".into(),
                id: "standup".into(),
            }
        );
        let mut days = value["days"].clone();
        for day in days.as_array_mut().unwrap() {
            day.as_object_mut().unwrap().remove("link");
        }
        assert_eq!(
            days,
            json!([
                {"day": "20260308", "state": "memory"},
                {"day": "20260309", "state": "not_ready"},
                {"day": "20260310", "state": "nothing_shared"},
                {"day": "20260311", "state": "unreadable"},
                {"day": "20260312", "state": "not_ready"},
                {"day": "20260313", "state": "nothing_shared"},
                {"day": "20260314", "state": "nothing_shared"},
            ])
        );
        let mut said = value["said"].clone();
        for quote in said.as_array_mut().unwrap() {
            quote.as_object_mut().unwrap().remove("link");
        }
        assert_eq!(
            said,
            json!([{
                "day": "20260309",
                "quote": "the owner's words",
                "uri": "sol://facets/work/activities/20260309#standup",
            }])
        );
        assert_matches_page(root.path(), sunday, &value);
        assert_eq!(value["activities_total"], 1);
    }

    fn folded_week(root: &Path, held: bool) -> Value {
        grant(
            root,
            &["transcripts", "facets", "body"],
            ReadScope::WholeJournal,
        );
        write_raw(
            root,
            "facets/work/facet.json",
            &json!({"id": "123e4567-e89b-42d3-a456-426614174000", "title": "Work", "description": "Work"}).to_string(),
        );
        let key = "20260308|work|run_week";
        let lines = if held {
            json!({key: {"sha256": "x", "hidden": false, "fields": {}}})
        } else {
            json!({})
        };
        let line = json!({"id": "run_week", "activity": "exercise", "title": "Morning Run",
            "created_at": 100, "stream": "import.strava", "segments": ["090000_300"]});
        let code = json!({"id": "body_run", "source": "body", "activity": "workout",
            "account": {"key": "import.strava\u{1f}1"},
            "converted": {"primary": key, "decided_at": "t", "lines": lines}});
        write_raw(
            root,
            "facets/work/activities/20260308.jsonl",
            &format!("{line}\n{code}\n"),
        );
        probe(root, json!({"week": "20260308"})).unwrap()
    }

    #[test]
    fn a_strava_line_a_code_record_holds_isnt_a_row() {
        let open = journal("solstone-week-unfolded-");
        assert_eq!(folded_week(open.path(), false)["activities_total"], 1);
        // An unconverted line is body data: without body it isn't a row, and
        // the week says why.
        whole(open.path());
        let value = probe(open.path(), json!({"week": "20260308"})).unwrap();
        assert_eq!(value["activities_total"], 0);
        assert_eq!(value["body_note"], crate::body_source::BODY_NOT_GRANTED);
        let held = journal("solstone-week-folded-");
        let value = folded_week(held.path(), true);
        assert_eq!(value["activities"], json!([]));
        assert_eq!(value["activities_total"], 0);
    }

    #[test]
    fn a_strava_line_a_code_record_holds_doesnt_make_a_later_week_familiar() {
        let root = journal("solstone-week-prior-folded-");
        whole(root.path());
        write_raw(
            root.path(),
            "facets/work/facet.json",
            &json!({"id": "123e4567-e89b-42d3-a456-426614174000", "title": "Work", "description": "Work"}).to_string(),
        );
        let key = "20260301|work|run_prior";
        let line = json!({"id": "run_prior", "activity": "exercise", "title": "Morning Run",
            "created_at": 50, "stream": "import.strava", "segments": ["090000_300"]});
        let code = json!({"id": "body_prior", "source": "body", "activity": "workout",
            "account": {"key": "import.strava\u{1f}2"},
            "converted": {"primary": key, "decided_at": "t",
                "lines": {key: {"sha256": "x", "hidden": false, "fields": {}}}}});
        write_raw(
            root.path(),
            "facets/work/activities/20260301.jsonl",
            &format!("{line}\n{code}\n"),
        );
        let row = |id: &str, title: &str, segment: &str| {
            format!(
                "{}\n",
                json!({"id": id, "activity": "meeting", "title": title, "created_at": 100,
                    "segments": [segment]})
            )
        };
        write_raw(
            root.path(),
            "facets/work/activities/20260308.jsonl",
            &(row("first", "Morning Run", "090000_100") + &row("second", "Kickoff", "100000_100")),
        );
        let value = probe(root.path(), json!({"week": "20260308"})).unwrap();
        let titles = value["activities"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["title"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(titles, ["Morning Run", "Kickoff"]);
    }

    #[test]
    fn a_full_week_says_how_many_it_left_out_of_the_rows() {
        let root = journal("solstone-week-capped-");
        whole(root.path());
        write_raw(
            root.path(),
            "facets/work/facet.json",
            &json!({"id": "123e4567-e89b-42d3-a456-426614174000", "title": "Work", "description": "Work"}).to_string(),
        );
        let lines = (1..=9)
            .map(|n| {
                format!(
                    "{}\n",
                    json!({
                        "id": format!("meeting_{n}"),
                        "activity": "meeting",
                        "title": format!("Meeting {n}"),
                        "created_at": 100,
                        "segments": [format!("09000{n}_{}", n * 100)],
                    })
                )
            })
            .collect::<String>();
        write_raw(root.path(), "facets/work/activities/20260308.jsonl", &lines);

        let value = probe(root.path(), json!({"week": "20260308"})).unwrap();
        assert_eq!(value["activities"].as_array().unwrap().len(), 7);
        assert_eq!(value["activities_total"], 9);
    }

    fn meeting_line(id: &str, title: &str, seconds: u32) -> String {
        format!(
            "{}\n",
            json!({
                "id": id,
                "activity": "meeting",
                "title": title,
                "created_at": 100,
                "segments": [format!("090000_{seconds}")],
            })
        )
    }

    #[test]
    fn a_busy_day_does_not_take_every_row() {
        let root = journal("solstone-week-busy-");
        whole(root.path());
        write_raw(
            root.path(),
            "facets/work/facet.json",
            &json!({"id": "123e4567-e89b-42d3-a456-426614174000", "title": "Work", "description": "Work"}).to_string(),
        );
        let mut busy = String::new();
        for n in 0..8 {
            busy.push_str(&meeting_line(
                &format!("long_{n}"),
                &format!("Long meeting {n}"),
                1000 - n * 100,
            ));
        }
        write_raw(root.path(), "facets/work/activities/20260311.jsonl", &busy);
        for (day, title) in [
            ("20260308", "Sunday errand"),
            ("20260309", "Monday errand"),
            ("20260310", "Tuesday errand"),
            ("20260312", "Thursday errand"),
            ("20260313", "Friday errand"),
            ("20260314", "Saturday errand"),
        ] {
            write_raw(
                root.path(),
                &format!("facets/work/activities/{day}.jsonl"),
                &meeting_line(&format!("errand_{day}"), title, 60),
            );
        }

        let value = probe(root.path(), json!({"week": "20260308"})).unwrap();
        let rows = value["activities"].as_array().unwrap();
        assert_eq!(rows.len(), 7);
        assert_eq!(value["activities_total"], 14);
        let days = rows
            .iter()
            .map(|row| row["day"].as_str().unwrap())
            .collect::<BTreeSet<_>>();
        assert_eq!(days.len(), 7);
        assert_eq!(
            rows.iter().filter(|row| row["day"] == "20260311").count(),
            1
        );
        assert!(rows.iter().any(|row| row["title"] == "Long meeting 0"));
        assert_eq!(value["intro"], "your week, a memory from each of 7 days.");
    }

    #[test]
    fn a_recurring_activity_keeps_its_place_when_days_spread() {
        let root = journal("solstone-week-dominant-");
        whole(root.path());
        write_raw(
            root.path(),
            "facets/work/facet.json",
            &json!({"id": "123e4567-e89b-42d3-a456-426614174000", "title": "Work", "description": "Work"}).to_string(),
        );
        for offset in 0..7 {
            let day = shift("20260308", offset);
            let lines = meeting_line("rehearsal", "The rehearsal", 2000)
                + &meeting_line(&format!("errand_{day}"), &format!("Errand {day}"), 60);
            write_raw(
                root.path(),
                &format!("facets/work/activities/{day}.jsonl"),
                &lines,
            );
        }

        let value = probe(root.path(), json!({"week": "20260308"})).unwrap();
        let rows = value["activities"].as_array().unwrap();
        let titles = rows
            .iter()
            .map(|row| row["title"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(titles[0], "The rehearsal");
        assert_eq!(rows[0]["day"], "20260308");
        assert_eq!(titles.len(), 7);
        assert_eq!(value["activities_total"], 14);
        assert!(!titles.contains(&"Errand 20260308"));
        assert_eq!(
            titles
                .iter()
                .filter(|title| title.starts_with("Errand"))
                .count(),
            6
        );
        let days = rows
            .iter()
            .map(|row| row["day"].as_str().unwrap())
            .collect::<BTreeSet<_>>();
        assert_eq!(days.len(), 7);
    }

    #[test]
    fn whole_journal_grant_advertises_and_calls_get_week() {
        let root = journal("solstone-week-advertised-");
        whole(root.path());
        let decision = evaluate_connection_read(root.path(), CONNECTION);
        let listed = advertised_tools_list(root.path(), &decision);
        let tool = listed["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|tool| tool["name"] == "get_week")
            .unwrap();
        assert_eq!(tool["annotations"]["readOnlyHint"], true);
        write_raw(
            root.path(),
            "reflections/weekly/20260308.md",
            "# only markdown",
        );
        let value = probe(root.path(), json!({})).unwrap();
        assert!(value["week"]["start"].is_string());
        assert_eq!(value["activities"], json!([]));
        // Any day names the week it falls in.
        assert_eq!(
            probe(root.path(), json!({"week": "20260309"})).unwrap()["week"]["start"],
            "20260308"
        );
    }

    #[test]
    fn missing_categories_keep_the_existing_refusal() {
        let cases = [
            (
                &["facets"][..],
                "this connection does not have the transcripts category",
            ),
            (
                &["transcripts"][..],
                "this connection does not have the summaries category",
            ),
            (
                &["entities"][..],
                "this connection does not have the transcripts and summaries category",
            ),
        ];
        for (categories, reason) in cases {
            let root = journal("solstone-week-missing-");
            grant(root.path(), categories, ReadScope::WholeJournal);
            assert!(!names(root.path()).iter().any(|name| name == "get_week"));
            assert_eq!(
                probe(root.path(), json!({})),
                Err(McpProbeError::PermissionDenied)
            );
            let entry = &page(root.path()).entries[0];
            assert_eq!(entry.outcome, RecordedOutcome::Refused);
            assert_eq!(entry.tool_name, ToolName::GetWeek);
            assert_eq!(entry.reason.as_deref(), Some(reason));
        }
    }

    #[test]
    fn category_failure_wins_over_a_chosen_facet_grant() {
        let root = journal("solstone-week-category-wins-");
        grant(
            root.path(),
            &["entities"],
            ReadScope::Facets {
                ids: vec!["facet-a".to_owned(), "facet-b".to_owned()],
            },
        );
        assert_eq!(
            probe(root.path(), json!({})),
            Err(McpProbeError::PermissionDenied)
        );
        assert_eq!(
            page(root.path()).entries[0].reason.as_deref(),
            Some("this connection does not have the transcripts and summaries category")
        );
    }

    #[test]
    fn chosen_facets_do_not_see_a_week_even_with_every_facet() {
        let root = journal("solstone-week-chosen-");
        for (name, id) in [("alpha", "facet-a"), ("beta", "facet-b")] {
            write_raw(
                root.path(),
                &format!("facets/{name}/facet.json"),
                &json!({"id": id, "title": name, "description": name}).to_string(),
            );
        }
        let mut ids = solstone_core_facets::list_declared_facet_names(root.path())
            .unwrap()
            .into_iter()
            .map(|name| {
                solstone_core_facets::read_facet_declaration(root.path(), &name)
                    .unwrap()
                    .unwrap()
                    .value()["id"]
                    .as_str()
                    .unwrap()
                    .to_owned()
            })
            .collect::<Vec<_>>();
        ids.sort();
        assert_eq!(ids, vec!["facet-a".to_owned(), "facet-b".to_owned()]);
        grant(
            root.path(),
            &["transcripts", "facets"],
            ReadScope::Facets { ids },
        );
        assert!(!names(root.path()).iter().any(|name| name == "get_week"));
        assert_eq!(
            probe(root.path(), json!({})),
            Err(McpProbeError::PermissionDenied)
        );
        let reason = page(root.path()).entries[0].reason.clone().unwrap();
        assert_eq!(reason, WHOLE_JOURNAL);
        assert!(!reason.contains("does not have the"));
    }

    #[test]
    fn revoked_and_absent_grants_stay_on_the_denied_path() {
        let absent = journal("solstone-week-absent-grant-");
        assert!(!names(absent.path()).iter().any(|name| name == "get_week"));
        assert_eq!(
            probe(absent.path(), json!({})),
            Err(McpProbeError::PermissionDenied)
        );
        let absent_entry = &page(absent.path()).entries[0];
        assert_eq!(absent_entry.outcome, RecordedOutcome::Refused);
        assert_eq!(
            absent_entry.reason.as_deref(),
            Some("this connection has no read permission")
        );

        let revoked = journal("solstone-week-revoked-");
        whole(revoked.path());
        PermissionStore::open(revoked.path())
            .clear_permission(CONNECTION)
            .unwrap();
        assert!(!names(revoked.path()).iter().any(|name| name == "get_week"));
        assert_eq!(
            probe(revoked.path(), json!({})),
            Err(McpProbeError::PermissionDenied)
        );
        assert_eq!(
            page(revoked.path()).entries[0].reason.as_deref(),
            Some("this connection has no read permission")
        );
    }

    #[test]
    fn invalid_week_shapes_fail_before_any_journal_lookup() {
        let missing =
            crate::test_scratch().join(format!("solstone-week-no-journal-{}", std::process::id()));
        let _ = fs::remove_dir_all(&missing);
        assert!(!missing.exists());
        for week in [
            "2026/03/08",
            "..",
            r"C:\20260308",
            "20260308/../..",
            "20260231",
        ] {
            assert_eq!(
                validate(Some(&json!({"week": week}))),
                Err(ToolError::InvalidInput),
                "{week}"
            );
            assert_eq!(
                run_mcp_probe(&missing, CONNECTION, "get_week", &json!({"week": week})),
                Err(McpProbeError::InvalidInput),
                "{week}"
            );
        }
        assert!(!missing.exists());
    }

    #[test]
    fn absent_weeks_are_empty_answers() {
        let cases = [
            ("newest-missing", None, false),
            ("sunday-missing-dir", Some("20260308"), false),
            ("sunday-missing-file", Some("20260308"), true),
            ("markdown-only", None, true),
        ];
        for (name, week, create_weekly) in cases {
            let root = journal(&format!("solstone-week-empty-{name}-"));
            whole(root.path());
            if create_weekly {
                write_raw(
                    root.path(),
                    "reflections/weekly/20260308.md",
                    "# pre-format",
                );
            }
            let arguments = match week {
                Some(day) => json!({"week": day}),
                None => json!({}),
            };
            let value = probe(root.path(), arguments.clone()).unwrap();
            assert!(value["week"]["start"].is_string());
            assert_eq!(value["activities"], json!([]));
            assert_eq!(value["memories"], json!([]));
            assert_eq!(value["said"], json!([]));
            let output = dispatch_week(root.path(), arguments).unwrap();
            assert!(output.value["week"]["start"].is_string());
            assert!(output.empty_note.is_none());
        }
        // A day inside a week, in either form a day is written, reads that week.
        let mon_root = journal("solstone-week-empty-mon-");
        whole(mon_root.path());
        for day in ["20260309", "2026-03-09"] {
            let mon_out = dispatch_week(mon_root.path(), json!({"week": day})).unwrap();
            assert_eq!(mon_out.value["week"]["start"], "20260308", "{day}");
            assert!(mon_out.empty_note.is_none());
        }
        assert_eq!(
            validate(Some(&json!({"week": "2026-03-08"})))
                .unwrap()
                .query,
            super::WeekQuery::Single(Some("20260308".to_owned()))
        );

        assert_eq!(
            validate(None).unwrap().query,
            super::WeekQuery::Single(None)
        );
        assert_eq!(
            validate(Some(&Value::Null)).unwrap().query,
            super::WeekQuery::Single(None)
        );
        assert_eq!(
            validate(Some(&json!({"week": null}))).unwrap().query,
            super::WeekQuery::Single(None)
        );
    }

    #[test]
    fn an_invalid_covering_page_cannot_supply_a_day() {
        let root = journal("solstone-week-monday-");
        whole(root.path());
        write_raw(
            root.path(),
            "reflections/weekly/20260309.json",
            r#"{"version":1,"sentinel":"SENTINEL_MONDAY"}"#,
        );
        let value = probe(root.path(), json!({"week": "20260309"})).unwrap();
        assert_eq!(value["week"]["start"], "20260308");
        assert!(!value.to_string().contains("SENTINEL_MONDAY"));
        assert_eq!(
            page(root.path()).entries[0].outcome,
            RecordedOutcome::Served
        );
    }

    #[test]
    fn an_untrusted_newest_week_does_not_fall_through() {
        let root = journal("solstone-week-untrusted-newest-");
        whole(root.path());
        let older = document(
            "20260308",
            &[one_memory("OLDER_WEEK_MEMORY", "sol://older")],
            "[]",
        );
        write_raw(root.path(), "reflections/weekly/20260308.json", &older);
        write_raw(
            root.path(),
            "reflections/weekly/20260315.json",
            r#"{"version":2,"days":[]}"#,
        );
        let value = probe(root.path(), json!({"week": "20260315"})).unwrap();
        assert_unreadable(&value);
        assert_eq!(value["said"], json!([]));
        assert!(value["previous"].is_null());
        assert!(value["next"].is_null());
        assert_eq!(value["days"], json!([]));
    }

    #[test]
    fn single_week_uses_the_owner_calendar_and_leaves_future_cells_out() {
        let temp = journal("solstone-week-country-");
        let root = temp.path();
        whole(root);
        for (country, start) in [
            ("US", "20251228"),
            ("ES", "20251229"),
            ("MV", "20260102"),
            ("EG", "20260103"),
        ] {
            region(root, country);
            let value = probe(root, json!({"week": "20260103"})).unwrap();
            assert_eq!(
                value["week"],
                json!({"start": start, "end": shift(start,6)})
            );
            let today = jiff::Timestamp::now()
                .to_zoned_datetime(jiff::tz::TimeZone::UTC)
                .date();
            let current = solstone_core_time::day_key(solstone_core_time::week_start(
                today,
                super::week_day(start).unwrap().weekday(),
            ));
            write_raw(
                root,
                &format!("reflections/weekly/{current}.json"),
                &document(&current, &[], "[]"),
            );
            let omitted = probe(root, json!({})).unwrap();
            assert_eq!(
                omitted["week"],
                json!({"start":current,"end":shift(&current,6)})
            );
            assert_eq!(
                omitted["days"].as_array().unwrap().last().unwrap()["day"],
                solstone_core_time::day_key(today)
            );
        }
    }

    #[test]
    fn a_live_activity_can_be_ahead_of_the_journal_but_not_of_every_zone() {
        let temp = journal("solstone-week-travel-");
        let root = temp.path();
        whole(root);
        let latest = jiff::Timestamp::now()
            .to_zoned_datetime(jiff::tz::TimeZone::get("Pacific/Kiritimati").unwrap())
            .date();
        // Keep both days in the same week.
        let country = if latest.weekday() == jiff::civil::Weekday::Sunday {
            "US"
        } else {
            "ES"
        };
        write_raw(
            root,
            "config/journal.json",
            &json!({"identity":{"region":country,"timezone":"Etc/GMT+12"}}).to_string(),
        );
        write_raw(
            root,
            "facets/work/facet.json",
            r#"{"id":"123e4567-e89b-42d3-a456-426614174000","title":"Work","description":"Work"}"#,
        );
        let day = solstone_core_time::day_key(latest);
        for (key, title) in [(&day, "Travel"), (&shift(&day, 1), "Future")] {
            write_raw(
                root,
                &format!("facets/work/activities/{key}.jsonl"),
                &json!({"id":"a1","title":title,"created_at":100,"segments":["080000_600"]})
                    .to_string(),
            );
        }
        let value = probe(root, json!({"week":day})).unwrap();
        assert_eq!(value["activities_total"], 1);
        assert_eq!(value["activities"][0]["day"], day);
        assert!(!value.to_string().contains("Future"));
    }

    #[test]
    fn regrouped_week_has_sparse_days_and_distinct_calendar_neighbors() {
        let temp = journal("solstone-week-spill-");
        let root = temp.path();
        whole(root);
        region(root, "ES");
        let read = || probe(root, json!({"week":"20260103"})).unwrap();
        for start in ["20251228", "20260118"] {
            write_raw(
                root,
                &format!("reflections/weekly/{start}.json"),
                &document(start, &[], "[]"),
            );
        }
        let value = read();
        assert_eq!(value["previous"], "20251222");
        assert_eq!(value["next"], "20260112");
        let days = value["days"].as_array().unwrap();
        assert_eq!(days.len(), 6);
        for (offset, day) in days.iter().enumerate() {
            assert_eq!(day["day"], shift("20251229", offset as i64));
        }
        let range = probe(root, json!({"day_from":"20260103","day_to":"20260104"})).unwrap();
        assert!(range["days"][1].get("state").is_none());
        write_raw(root, "reflections/weekly/20260104.json", "{");
        let damaged = read();
        assert_eq!(damaged["days"][5]["state"], "nothing_shared");
        assert_eq!(damaged["days"][6]["state"], "unreadable");
        let range = probe(root, json!({"day_from":"20260104","day_to":"20260104"})).unwrap();
        assert_eq!(range["days"][0]["state"], "unreadable");
    }

    #[test]
    fn range_week_cursor_keeps_calendar_but_rechecks_omissions_after_a_byte_cut() {
        let temp = journal("solstone-week-switch-");
        let root = temp.path();
        whole(root);
        region(root, "ES");
        write_raw(
            root,
            "reflections/weekly/20251228.json",
            &document(
                "20251228",
                &[Memory {
                    day_offset: 5,
                    ..one_memory("older", "sol://older")
                }],
                "[]",
            ),
        );
        write_raw(
            root,
            "reflections/weekly/20260102.json",
            &document(
                "20260102",
                &[Memory {
                    key: "winner",
                    ..one_memory("newer", "sol://newer")
                }],
                "[]",
            ),
        );
        let crate::permissions::PermissionDecision::Snapshot(snapshot) =
            evaluate_connection_read(root, CONNECTION)
        else {
            panic!("expected snapshot")
        };
        let read = |cursor: Option<&str>| {
            super::project_range_with_limits(
                root,
                "20260101",
                "20260102",
                cursor,
                DispatchPrincipal {
                    connection: CONNECTION,
                    agent_identity: CONNECTION,
                },
                &snapshot,
                &BTreeSet::new(),
                10,
                1,
            )
            .unwrap()
        };
        let first = read(None);
        assert_eq!(first.targets, ["calendar_week:20251229", "week:20251228"]);
        let cursor = first.value["next_cursor"].as_str().unwrap();
        assert_eq!(read(Some(cursor)).value["days"][0]["state"], "memory");
        write_left_out(root, &["winner"]);
        let single = probe(root, json!({"week":"20260102"})).unwrap();
        assert_eq!(single["days"][4]["state"], "not_on_page");
        region(root, "US");
        let second = read(Some(cursor));
        assert_eq!(second.targets, ["calendar_week:20251229", "week:20260102"]);
        assert_eq!(second.value["days"][0]["day"], "20260102");
        assert_eq!(second.value["days"][0]["state"], "not_on_page");
        assert!(second.value["next_cursor"].is_null());
        let fresh = probe(root, json!({"day_from":"20260102","day_to":"20260102"})).unwrap();
        assert_eq!(fresh["days"][0]["state"], "memory");

        // The correction covers the newer original, but not the older one.
        // Even after the switch a continuation may not refill its slot.
        write_left_out(root, &[]);
        let asks = "health/owner-asks.json";
        write_raw(
            root,
            asks,
            r#"{"version":1,"asks":{"a":{"cause":"trash:op","day":"20260107","week":{}}}}"#,
        );
        assert_eq!(read(Some(cursor)).value["days"][0]["state"], "unreadable");
        assert_eq!(
            probe(root, json!({"week":"20260102"})).unwrap()["days"][5]["state"],
            "memory"
        );
        write_raw(root, asks, "{");
        assert_eq!(read(Some(cursor)).value["days"][0]["state"], "unreadable");
        assert_eq!(
            probe(root, json!({"week":"20260102"})).unwrap()["days"][5]["state"],
            "unreadable"
        );
        write_raw(root, asks, r#"{"version":1,"asks":{}}"#);
        assert_eq!(read(Some(cursor)).value["days"][0]["state"], "memory");
    }

    #[test]
    fn a_served_week_matches_the_page_and_keeps_neighbors() {
        let root = journal("solstone-week-parity-");
        whole(root.path());
        let fixture =
            include_str!("../../../../../tests/fixtures/journal/reflections/weekly/20260308.json");
        write_raw(
            root.path(),
            "reflections/weekly/20260301.json",
            &document("20260301", &[one_memory("earlier", "sol://earlier")], "[]"),
        );
        write_raw(root.path(), "reflections/weekly/20260308.json", fixture);
        write_raw(
            root.path(),
            "reflections/weekly/20260315.json",
            &document("20260315", &[one_memory("later", "sol://later")], "[]"),
        );
        write_raw(root.path(), "reflections/weekly/notadate.json", "{}");
        write_raw(root.path(), "reflections/weekly/20260399.json", "{}");
        write_raw(
            root.path(),
            "reflections/weekly/20260322.json",
            r#"{"version":2,"days":[]}"#,
        );
        let value = probe(root.path(), json!({"week": "20260308"})).unwrap();
        assert_closed(&value);
        assert_eq!(value["week"]["start"], "20260308");
        assert_eq!(value["week"]["end"], "20260314");
        assert_matches_page(root.path(), "20260308", &value);
        assert_eq!(value["said"].as_array().unwrap().len(), 0);
        let shape = page(root.path()).entries[0].result.clone().unwrap();
        assert_eq!(
            page(root.path()).entries[0].outcome,
            RecordedOutcome::Served
        );
        assert_eq!(shape.count, 1);
        assert_eq!(shape.targets, vec!["week:20260308".to_owned()]);

        let middle = probe(root.path(), json!({"week": "20260315"})).unwrap();
        assert_eq!(middle["previous"], "20260308");
        assert!(middle["next"].is_null());
    }

    #[test]
    fn saved_days_without_activity_do_not_get_an_empty_intro() {
        let root = journal("solstone-week-intro-");
        let root = root.path();
        whole(root);
        write_raw(
            root,
            "reflections/weekly/20260308.json",
            &document("20260308", &[one_memory("saved", "sol://saved")], "[]"),
        );
        for (country, start) in [("US", "20260308"), ("ES", "20260302")] {
            region(root, country);
            let week = probe(root, json!({"week": "20260308"})).unwrap();
            assert_eq!(week["week"]["start"], start);
            assert_eq!(week["days"][0]["day"], "20260308");
            assert_eq!(week["days"][0]["state"], "memory");
            assert_eq!(week["memories"], json!([]));
            assert_eq!(week["said"], json!([]));
            assert_eq!(week.get("intro"), Some(&Value::Null));
        }

        region(root, "US");
        write_raw(
            root,
            "facets/work/facet.json",
            r#"{"id":"123e4567-e89b-42d3-a456-426614174000","title":"Work","description":"Work"}"#,
        );
        write_raw(
            root,
            "facets/work/activities/20260309.jsonl",
            r#"{"id":"review","activity":"meeting","title":"Review","created_at":100,"segments":["090000_300"]}"#,
        );
        let mixed = probe(root, json!({"week": "20260308"})).unwrap();
        assert_eq!(mixed["days"][0]["state"], "memory");
        assert_eq!(mixed["memories"].as_array().unwrap().len(), 1);
        assert_eq!(mixed["memories"][0]["day"], "20260309");
        assert_eq!(mixed["intro"], json!(super::format_week_intro(1, 0)));
    }

    #[test]
    fn quote_only_and_fully_left_out_weeks_are_still_served() {
        let sunday = "20260308";
        let quote_uri = "sol://facets/work/activities/20260308#meeting_1";
        let quote = said_item("s0", "quote-key", sunday, "the owner's words", quote_uri);

        let quote_only = journal("solstone-week-quote-only-");
        whole(quote_only.path());
        write_raw(
            quote_only.path(),
            "reflections/weekly/20260308.json",
            &document(sunday, &[], &format!("[{quote}]")),
        );
        let value = probe(quote_only.path(), json!({"week": sunday})).unwrap();
        assert_closed(&value);
        assert_eq!(value["intro"], "nothing from this week is on this page.");
        assert!(value["memories"].as_array().unwrap().is_empty());
        assert!(value["said"].as_array().unwrap().is_empty());
        assert_matches_page(quote_only.path(), sunday, &value);
        assert_eq!(
            page(quote_only.path()).entries[0].outcome,
            RecordedOutcome::Served
        );
        assert_eq!(
            page(quote_only.path()).entries[0]
                .result
                .as_ref()
                .unwrap()
                .count,
            1
        );

        let hidden = journal("solstone-week-all-left-out-");
        whole(hidden.path());
        write_raw(
            hidden.path(),
            "reflections/weekly/20260308.json",
            &document(sunday, &[one_memory("HIDDEN_MEMORY", "sol://hidden")], "[]"),
        );
        write_left_out(hidden.path(), &["memory-key"]);
        let value = probe(hidden.path(), json!({"week": sunday})).unwrap();
        assert_closed(&value);
        assert_eq!(value["intro"], "nothing from this week is on this page.");
        assert!(value["memories"].as_array().unwrap().is_empty());
        assert!(!value.to_string().contains("HIDDEN_MEMORY"));
        assert_matches_page(hidden.path(), sunday, &value);
        let served = page(hidden.path()).entries[0].result.clone().unwrap();
        assert_eq!(
            page(hidden.path()).entries[0].outcome,
            RecordedOutcome::Served
        );
        assert_eq!(served.count, 1);
        assert_eq!(served.targets, vec!["week:20260308".to_owned()]);

        let kept_quote = journal("solstone-week-quote-kept-");
        whole(kept_quote.path());
        write_raw(
            kept_quote.path(),
            "reflections/weekly/20260308.json",
            &document(
                sunday,
                &[one_memory("HIDDEN_MEMORY", "sol://hidden")],
                &format!("[{quote}]"),
            ),
        );
        write_left_out(kept_quote.path(), &["memory-key"]);
        let value = probe(kept_quote.path(), json!({"week": sunday})).unwrap();
        assert_eq!(value["intro"], "nothing from this week is on this page.");
        assert!(value["memories"].as_array().unwrap().is_empty());
        assert!(value["said"].as_array().unwrap().is_empty());
        assert!(!value.to_string().contains("HIDDEN_MEMORY"));
        assert_matches_page(kept_quote.path(), sunday, &value);
        assert_eq!(
            page(kept_quote.path()).entries[0]
                .result
                .as_ref()
                .unwrap()
                .count,
            1
        );
    }

    fn active_markup(text: &str) -> bool {
        use pulldown_cmark::{Event, Options, Parser, Tag};
        Parser::new_ext(text, Options::all()).any(|event| {
            matches!(
                event,
                Event::Start(Tag::Image { .. } | Tag::Link { .. })
                    | Event::Html(_)
                    | Event::InlineHtml(_)
            )
        })
    }

    #[test]
    fn journal_text_in_a_week_read_stays_inert_in_both_channels() {
        let sunday = "20260308";
        let uri = "sol://facets/work/activities/20260308#meeting_1";
        // An unclosed bracket in one value and a link tail in another: escaped
        // one value at a time, they could still meet in the JSON text channel.
        let title = "open [here ![cover](https://example.test/cover.png) <img src=x>";
        let quote = "](https://example.test/joined)";
        let root = journal("solstone-week-literal-");
        whole(root.path());
        let facet_dir = root.path().join("facets/work");
        fs::create_dir_all(facet_dir.join("activities")).unwrap();
        fs::write(
            facet_dir.join("facet.json"),
            json!({"id": "123e4567-e89b-42d3-a456-426614174000", "title": "Work", "description": "Work"}).to_string(),
        )
        .unwrap();
        fs::write(
            facet_dir.join("activities/20260308.jsonl"),
            json!({"id": "meeting_1", "title": title, "created_at": 100, "segments":["090000_300"]})
                .to_string() + "\n",
        )
        .unwrap();
        owner_speech(root.path(), sunday, "090000_300", quote);
        let memory = Memory {
            id: "m0",
            key: "memory-key",
            day_offset: 0,
            text: "KEPT_MEMORY",
            uri,
            refs: &[],
        };
        let said = said_item(
            "quote-1",
            &said_key(sunday, "work", "meeting_1", quote),
            sunday,
            quote,
            uri,
        );
        write_raw(
            root.path(),
            "reflections/weekly/20260308.json",
            &document(sunday, &[memory], &format!("[{said}]")),
        );
        assert!(active_markup(title), "positive control");

        let week = probe(root.path(), json!({"week": sunday})).unwrap();
        let shown = week["activities"][0]["title"].as_str().unwrap();
        assert!(!active_markup(shown), "{shown}");
        assert_eq!(
            pulldown_cmark::Parser::new(shown)
                .filter_map(|event| match event {
                    pulldown_cmark::Event::Text(text) => Some(text.into_string()),
                    _ => None,
                })
                .collect::<String>(),
            title
        );
        let memory_text = week["memories"][0]["text"].as_str().unwrap();
        assert!(!active_markup(memory_text), "{memory_text}");
        assert_eq!(week["said"][0]["quote"], quote);
        assert_eq!(
            week["said"][0]["uri"], uri,
            "a source location keeps its bytes"
        );

        let plain = tool_result(week.clone(), None);
        assert!(
            active_markup(plain["content"][0]["text"].as_str().unwrap()),
            "the two values meet in plain JSON text"
        );
        let served = crate::jsonrpc::literal_tool_result(week.clone(), None);
        let text = served["content"][0]["text"].as_str().unwrap();
        assert!(!active_markup(text), "{text}");
        assert_eq!(serde_json::from_str::<Value>(text).unwrap(), week);
        assert_eq!(served["structuredContent"], week);
    }

    #[test]
    fn memory_and_quote_leave_outs_are_independent() {
        let sunday = "20260308";
        let facet = "work";
        let record_id = "meeting_1";
        let uri = "sol://facets/work/activities/20260308#meeting_1";
        let omitted = "OMITTED_QUOTE_SENTINEL";
        let restored = "RESTORED_QUOTE";
        let old_key = said_key(sunday, facet, record_id, omitted);
        let new_key = said_key(sunday, facet, record_id, restored);
        assert_ne!(old_key, new_key);
        let root = journal("solstone-week-keys-");
        whole(root.path());
        let facet_dir = root.path().join("facets/work");
        fs::create_dir_all(&facet_dir).unwrap();
        fs::write(
            facet_dir.join("facet.json"),
            json!({"id": "123e4567-e89b-42d3-a456-426614174000", "title": "Work", "description": "Work"}).to_string(),
        ).unwrap();
        let act_dir = facet_dir.join("activities");
        fs::create_dir_all(&act_dir).unwrap();
        fs::write(
            act_dir.join("20260308.jsonl"),
            json!({"id": "meeting_1", "title": "KEPT_MEMORY", "created_at": 100, "segments":["090000_300"]}).to_string()
                + "\n",
        )
        .unwrap();

        let memory = Memory {
            id: "m0",
            key: "memory-key",
            day_offset: 0,
            text: "KEPT_MEMORY",
            uri,
            refs: &[],
        };
        owner_speech(
            root.path(),
            sunday,
            "090000_300",
            &format!("{omitted}. {restored}."),
        );
        let write_quote = |id: &str, key: &str, quote: &str| {
            let said = said_item(id, key, sunday, quote, uri);
            write_raw(
                root.path(),
                "reflections/weekly/20260308.json",
                &document(sunday, &[memory], &format!("[{said}]")),
            );
        };
        write_left_out(root.path(), &[&old_key]);
        write_quote("quote-1", &old_key, omitted);
        let hidden = probe(root.path(), json!({"week": sunday})).unwrap();
        assert_closed(&hidden);
        assert!(hidden["said"].as_array().unwrap().is_empty());
        assert!(!hidden.to_string().contains(omitted));
        assert_eq!(
            hidden["memories"][0]["text"],
            "KEPT_MEMORY (09:00:00 - 09:05:00)"
        );
        assert!(hidden["memories"][0]["source"].is_string());
        assert_eq!(hidden["days"][0]["state"], "memory");

        write_quote("quote-2", &old_key, omitted);
        let rewritten = probe(root.path(), json!({"week": sunday})).unwrap();
        assert!(rewritten["said"].as_array().unwrap().is_empty());
        assert!(!rewritten.to_string().contains(omitted));
        assert_eq!(
            rewritten["memories"][0]["text"],
            hidden["memories"][0]["text"]
        );
        assert_eq!(
            rewritten["memories"][0]["day"],
            hidden["memories"][0]["day"]
        );
        assert_eq!(
            rewritten["memories"][0]["refs"],
            hidden["memories"][0]["refs"]
        );
        assert!(rewritten["memories"][0]["source"].is_string());

        write_quote("quote-2", &new_key, restored);
        let back = probe(root.path(), json!({"week": sunday})).unwrap();
        assert_eq!(back["said"][0]["quote"], restored);
        assert_eq!(back["said"][0]["uri"], uri);
        assert!(!back.to_string().contains(omitted));
        assert_eq!(back["memories"][0]["text"], hidden["memories"][0]["text"]);
        assert_eq!(back["memories"][0]["day"], hidden["memories"][0]["day"]);
        assert_eq!(back["memories"][0]["refs"], hidden["memories"][0]["refs"]);
        assert!(back["memories"][0]["source"].is_string());
        assert_matches_page(root.path(), sunday, &back);
    }

    #[test]
    fn a_week_and_a_range_require_the_same_live_spoken_sentence() {
        let root = journal("week-live-speech-");
        let root = root.path();
        whole(root);
        let day = "20260308";
        let segment = "090000_300";
        let words = "These are the exact spoken words.";
        let uri = "sol://facets/work/activities/20260308#meeting";
        write_raw(
            root,
            "facets/work/facet.json",
            &json!({"id": "123e4567-e89b-42d3-a456-426614174000", "title": "Work"}).to_string(),
        );
        let activity = |stream, hidden| {
            write_raw(root, "facets/work/activities/20260308.jsonl", &json!({"id":"meeting","title":"Morning meeting","stream":stream,"hidden":hidden,"segments":[segment]}).to_string())
        };
        let speech_file = format!("{day}/mic/{segment}/audio.jsonl");
        let write_quote = |file: Option<&str>, id: i64| {
            let mut item: Value =
                serde_json::from_str(&said_item("s0", "quote-key", day, words, uri)).unwrap();
            if let Some(file) = file {
                item["source"]["speech_file"] = json!(file);
                item["source"]["sentence_id"] = json!(id);
            }
            write_raw(
                root,
                "reflections/weekly/20260308.json",
                &document(day, &[], &json!([item]).to_string()),
            );
        };
        let check = |expected| {
            let week = probe(root, json!({"week":day})).unwrap();
            let range = probe(root, json!({"day_from":day,"day_to":day})).unwrap();
            assert_eq!(week["said"][0]["quote"].as_str(), expected);
            assert_eq!(range["days"][0]["said"][0]["quote"].as_str(), expected);
            if expected.is_none() {
                assert!(week["said"].as_array().unwrap().is_empty());
                assert!(range["days"][0].get("said").is_none());
            }
        };
        activity("mic", false);
        owner_speech(root, day, segment, words);
        write_quote(None, 0);
        check(Some(words));
        write_quote(Some(&speech_file), 1);
        check(Some(words));
        region(root, "ES");
        check(Some(words));
        // A quote on the Sunday spill belongs only to that date.
        let earlier = probe(root, json!({"day_from":"20260302","day_to":"20260307"})).unwrap();
        assert!(!earlier.to_string().contains(words));
        let asks = "health/owner-asks.json";
        write_raw(
            root,
            asks,
            r#"{"version":1,"asks":{"a":{"cause":"trash:op","day":"20260314","week":{}}}}"#,
        );
        check(None);
        write_raw(root, asks, r#"{"version":1,"asks":{}}"#);
        check(Some(words));
        write_raw(root, "health/week-left-out.json", "{");
        check(None);
        write_left_out(root, &[]);
        check(Some(words));
        write_quote(Some(&speech_file), 2);
        check(None);
        write_quote(Some("../imports/unrelated.jsonl"), 1);
        check(None);
        write_quote(Some(&speech_file), 1);
        // A different person with the owner's display name did not say it as the owner.
        write_raw(
            root,
            "entities/guest/entity.json",
            &json!({"id":"guest","type":"Person","name":"Ari"}).to_string(),
        );
        let labels = format!("chronicle/{day}/mic/{segment}/talents/speaker_labels.json");
        write_raw(
            root,
            &labels,
            &json!({"labels":[{"sentence_id":1,"speaker":"guest","method":"user_confirmed"}]})
                .to_string(),
        );
        check(None);
        owner_speech(root, day, segment, words);
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let outside = journal("week-live-speech-outside-");
            let linked = root.join(&labels);
            let target = outside.path().join("labels.json");
            fs::rename(&linked, &target).unwrap();
            symlink(&target, &linked).unwrap();
            check(None);
            fs::remove_file(&linked).unwrap();
            fs::rename(target, linked).unwrap();
            check(Some(words));
        }
        use solstone_core_speaker_resolve::owner_line_labels::{
            LineSpeaker, OwnerLine, set_owner_line_labels,
        };
        let line = OwnerLine {
            segment_dir: root.join("chronicle").join(day).join("mic").join(segment),
            source: "audio".into(),
            sentence_id: 1,
        };
        for (answer, expected) in [
            (LineSpeaker::Unknown, None),
            (LineSpeaker::Owner, Some(words)),
        ] {
            set_owner_line_labels(root, std::slice::from_ref(&line), &answer).unwrap();
            check(expected);
        }
        let tombstone = format!("chronicle/{day}/mic/{segment}/tombstone.json");
        write_raw(root, &tombstone, "{}");
        check(None);
        fs::remove_file(root.join(tombstone)).unwrap();
        check(Some(words));
        activity("mic", true);
        check(None);
        activity("mic", false);
        fs::remove_file(root.join("chronicle").join(&speech_file)).unwrap();
        check(None);
        // An older AI export can carry the same words, basename and a stale label.
        let chat = format!("chronicle/{day}/import.claude/{segment}");
        write_raw(
            root,
            &format!("{chat}/imported_audio.jsonl"),
            &json!({"start":"00:00:01","speaker":"You","text":words}).to_string(),
        );
        write_raw(
            root,
            &format!("{chat}/talents/speaker_labels.json"),
            &json!({"labels":[{"sentence_id":1,"speaker":"owner","method":"user_confirmed"}]})
                .to_string(),
        );
        activity("import.claude", false);
        write_quote(None, 0);
        check(None);
    }

    #[test]
    fn both_week_reads_respect_memory_omissions_when_the_file_is_unreadable() {
        let root = journal("solstone-week-omission-state-");
        whole(root.path());
        let sunday = "20260308";
        write_raw(
            root.path(),
            "reflections/weekly/20260308.json",
            &document(sunday, &[one_memory("stored memory", "sol://memory")], "[]"),
        );
        let states = || {
            [
                json!({"week":sunday}),
                json!({"day_from":sunday,"day_to":sunday}),
            ]
            .map(|args| probe(root.path(), args).unwrap()["days"][0]["state"].clone())
        };
        assert_eq!(states(), [json!("memory"), json!("memory")]);
        write_raw(root.path(), "health/week-left-out.json", "{");
        assert_eq!(states(), [json!("not_on_page"), json!("not_on_page")]);
        // A later version's store may leave out more than this one reads: no
        // memory is given to a connection, whatever key it has.
        for later in [
            r#"{"keys":[],"more":1}"#,
            r#"{"keys":["another",{"week":"20260308"}]}"#,
        ] {
            write_raw(root.path(), "health/week-left-out.json", later);
            assert_eq!(
                states(),
                [json!("not_on_page"), json!("not_on_page")],
                "{later}"
            );
        }
        write_raw(root.path(), "health/week-left-out.json", r#"{"keys":[]}"#);
        assert_eq!(states(), [json!("memory"), json!("memory")]);
    }

    #[test]
    fn an_unreadable_said_list_releases_nothing() {
        let root = journal("solstone-week-said-unreadable-");
        whole(root.path());
        // A said value that is not an array stays a page and is unreadable.
        write_raw(
            root.path(),
            "reflections/weekly/20260308.json",
            &document(
                "20260308",
                &[one_memory("SENTINEL_MEMORY", "sol://memory")],
                r#"{"quote":"SENTINEL_QUOTE"}"#,
            ),
        );
        let value = probe(root.path(), json!({"week": "20260308"})).unwrap();
        assert_closed(&value);
        assert_eq!(value["said"], json!([]));
        assert!(!value.to_string().contains("SENTINEL_QUOTE"));
    }

    #[test]
    fn navigation_read_failures_refuse_but_malformed_candidates_are_skipped() {
        let root = journal("week-navigation-read-");
        whole(root.path());
        for sunday in ["20260308", "20260322"] {
            write_raw(
                root.path(),
                &format!("reflections/weekly/{sunday}.json"),
                &document(
                    sunday,
                    &[one_memory("VISIBLE_NAVIGATION_MEMORY", "sol://memory")],
                    "[]",
                ),
            );
        }
        let candidate = root.path().join("reflections/weekly/20260315.json");
        fs::create_dir(&candidate).unwrap();
        let value = dispatch_week(root.path(), json!({"week":"20260308"}))
            .unwrap()
            .value;
        assert!(value["next"].is_null());
        fs::remove_dir(&candidate).unwrap();
        fs::write(candidate, "not valid JSON").unwrap();
        let value = dispatch_week(root.path(), json!({"week":"20260308"}))
            .unwrap()
            .value;
        assert_eq!(value["next"], "20260322");
    }

    #[cfg(unix)]
    #[test]
    fn symlink_escapes_and_a_non_regular_newest_week_fail_closed() {
        use std::os::unix::fs::symlink;

        let outside = journal("solstone-week-outside-");
        let sentinel = "OUTSIDE_WEEK_SENTINEL";
        write_raw(
            outside.path(),
            "secret.json",
            &format!(r#"{{"text":"{sentinel}"}}"#),
        );
        write_raw(
            outside.path(),
            "reflections/weekly/20260315.json",
            &document("20260315", &[one_memory(sentinel, "sol://outside")], "[]"),
        );

        let linked_file = journal("solstone-week-linked-file-");
        whole(linked_file.path());
        fs::create_dir_all(linked_file.path().join("reflections/weekly")).unwrap();
        symlink(
            outside.path().join("secret.json"),
            linked_file.path().join("reflections/weekly/20260308.json"),
        )
        .unwrap();
        write_raw(
            linked_file.path(),
            "reflections/weekly/20260301.json",
            &document(
                "20260301",
                &[one_memory("OLDER_REAL_WEEK", "sol://older")],
                "[]",
            ),
        );
        for arguments in [json!({"week": "20260308"}), json!({})] {
            let res = probe(linked_file.path(), arguments).unwrap();
            if res["week"]["start"] == "20260308" {
                assert_unreadable(&res);
            } else {
                assert_closed(&res);
            }
            assert_eq!(res["days"], json!([]));
            assert_eq!(res["said"], json!([]));
            assert!(!res.to_string().contains(sentinel));
        }

        let linked_leave_out = journal("solstone-week-linked-left-");
        whole(linked_leave_out.path());
        write_raw(
            linked_leave_out.path(),
            "reflections/weekly/20260308.json",
            &document(
                "20260308",
                &[one_memory("VISIBLE_MEMORY", "sol://memory")],
                "[]",
            ),
        );
        fs::create_dir_all(linked_leave_out.path().join("health")).unwrap();
        symlink(
            outside.path().join("secret.json"),
            linked_leave_out.path().join("health/week-left-out.json"),
        )
        .unwrap();
        let res = probe(linked_leave_out.path(), json!({"week": "20260308"})).unwrap();
        assert_closed(&res);
        assert_eq!(res["said"], json!([]));
        assert!(!res.to_string().contains(sentinel));
        assert!(!res.to_string().contains("VISIBLE_MEMORY"));

        let linked_ancestor = journal("solstone-week-linked-ancestor-");
        whole(linked_ancestor.path());
        symlink(
            outside.path().join("reflections"),
            linked_ancestor.path().join("reflections"),
        )
        .unwrap();
        let res = probe(linked_ancestor.path(), json!({"week": "20260315"})).unwrap();
        assert_unreadable(&res);
        assert_eq!(res["said"], json!([]));
        assert_eq!(res["days"], json!([]));
        assert!(!res.to_string().contains(sentinel));

        let res_default = probe(linked_ancestor.path(), json!({})).unwrap();
        assert_unreadable(&res_default);
        assert_eq!(res_default["said"], json!([]));
        assert_eq!(res_default["days"], json!([]));
        assert!(!res_default.to_string().contains(sentinel));
        assert!(
            page(linked_ancestor.path())
                .entries
                .iter()
                .all(|entry| { !entry.reason.as_deref().unwrap_or("").contains(sentinel) })
        );
    }

    #[test]
    fn range_validation_enforces_exclusivity_bounds_and_dates() {
        // Leap year (366 inclusive days) and single day both validate.
        assert_eq!(
            validate(Some(
                &json!({"day_from": "2024-01-01", "day_to": "2024-12-31"})
            ))
            .unwrap()
            .query,
            super::WeekQuery::Range {
                day_from: "20240101".to_owned(),
                day_to: "20241231".to_owned(),
                cursor: None,
            }
        );
        assert_eq!(
            validate(Some(
                &json!({"day_from": "20250308", "day_to": "2025-03-08"})
            ))
            .unwrap()
            .query,
            super::WeekQuery::Range {
                day_from: "20250308".to_owned(),
                day_to: "20250308".to_owned(),
                cursor: None,
            }
        );

        for refused in [
            // Mutual exclusivity with week
            json!({"week": "2025-03-08", "day_from": "2025-03-01", "day_to": "2025-03-08"}),
            json!({"week": "2025-03-08", "day_from": "2025-03-01"}),
            json!({"week": "2025-03-08", "cursor": "tok"}),
            // Half-specified ranges and bare cursor
            json!({"day_from": "2025-03-01"}),
            json!({"day_to": "2025-03-08"}),
            json!({"cursor": "tok"}),
            // Reversed range
            json!({"day_from": "2025-03-09", "day_to": "2025-03-08"}),
            // 367 inclusive days (exceeds 366-day leap-year cap)
            json!({"day_from": "2024-01-01", "day_to": "2025-01-01"}),
        ] {
            assert_eq!(
                validate(Some(&refused)),
                Err(ToolError::WeekRangeArguments),
                "{refused}"
            );
        }
        assert!(
            ToolError::WeekRangeArguments
                .agent_message()
                .contains("366")
        );

        for bad_format in [
            json!({"day_from": "tuesday", "day_to": "2025-03-08"}),
            json!({"day_from": "2025-03-08", "day_to": "2025-02-30"}),
            json!({"day_from": "2025-03-01", "day_to": "2025-03-08", "cursor": ""}),
        ] {
            assert_eq!(
                validate(Some(&bad_format)),
                Err(ToolError::InvalidInput),
                "{bad_format}"
            );
        }
    }

    #[test]
    fn range_mode_returns_compact_day_rows_links_quotes_with_activity_titles_and_handles_missing_pages()
     {
        let root = journal("solstone-week-range-basic-");
        whole(root.path());
        write_raw(
            root.path(),
            "facets/company/facet.json",
            &json!({"id": "123e4567-e89b-42d3-a456-426614174000", "title": "Company", "description": "Company"}).to_string(),
        );
        write_raw(
            root.path(),
            "facets/household/facet.json",
            &json!({"id": "123e4567-e89b-42d3-a456-426614174001", "title": "Household", "description": "Household"}).to_string(),
        );

        // 2025-10-22 (in stored week 2025-10-19): one long top activity, two shorter
        // quoted activities (Gap Y2), plus a hidden activity whose quote must not
        // disclose its hidden title.
        write_raw(
            root.path(),
            "facets/company/activities/20251022.jsonl",
            &([
                json!({"id": "play", "title": "Came in for the afternoon play", "created_at": 100, "segments": ["140000_6840"]}).to_string(),
                json!({"id": "earl", "title": "Heard that the Earl had died", "created_at": 200, "segments": ["162000_360"]}).to_string(),
                json!({"id": "secret_act", "title": "HIDDEN_ACTIVITY_TITLE", "hidden": true, "created_at": 250, "segments": ["170000_120"]}).to_string(),
            ]
            .join("\n")
                + "\n"),
        );
        write_raw(
            root.path(),
            "facets/household/activities/20251022.jsonl",
            &(json!({"id": "tower", "title": "Spoke of an earl dead in the Tower", "created_at": 300, "segments": ["214000_120"]}).to_string()
                + "\n"),
        );

        // 2025-10-26 (in week 2025-10-26, which intentionally has NO stored week page).
        write_raw(
            root.path(),
            "facets/company/activities/20251026.jsonl",
            &(json!({"id": "rehearsal", "title": "Morning rehearsal", "created_at": 400, "segments": ["090000_1800"]}).to_string()
                + "\n"),
        );

        owner_speech(root.path(), "20251022", "162000_360", "Not for my hand.");
        owner_speech(
            root.path(),
            "20251022",
            "214000_120",
            "Leave him his death.",
        );
        owner_speech(root.path(), "20251022", "170000_120", "Quiet aside.");
        let q1_key = said_key("20251022", "company", "earl", "Not for my hand.");
        let q2_key = said_key("20251022", "household", "tower", "Leave him his death.");
        let q3_key = said_key("20251022", "company", "secret_act", "Quiet aside.");
        let q_left_out = said_key("20251022", "company", "earl", "LEFT_OUT_QUOTE");
        let q_outside_range = said_key("20251019", "company", "sunday", "SUNDAY_OUTSIDE_RANGE");
        let said_json = format!(
            "[{}]",
            [
                said_item(
                    "s1",
                    &q1_key,
                    "20251022",
                    "Not for my hand.",
                    "sol://facets/company/activities/20251022#earl",
                ),
                said_item(
                    "s2",
                    &q2_key,
                    "20251022",
                    "Leave him his death.",
                    "sol://facets/household/activities/20251022#tower",
                ),
                said_item(
                    "s3",
                    &q3_key,
                    "20251022",
                    "Quiet aside.",
                    "sol://facets/company/activities/20251022#secret_act",
                ),
                said_item(
                    "s4",
                    &q_left_out,
                    "20251022",
                    "LEFT_OUT_QUOTE",
                    "sol://facets/company/activities/20251022#earl",
                ),
                said_item(
                    "s5",
                    &q_outside_range,
                    "20251019",
                    "SUNDAY_OUTSIDE_RANGE",
                    "sol://facets/company/activities/20251019#sunday",
                ),
            ]
            .join(",")
        );
        let mem = Memory {
            id: "m3",
            key: "mem-20251022",
            day_offset: 3,
            text: "Stored page memory",
            uri: "sol://chronicle/20251022/talents/morning_briefing",
            refs: &[],
        };
        write_raw(
            root.path(),
            "reflections/weekly/20251019.json",
            &document("20251019", &[mem], &said_json),
        );
        write_left_out(root.path(), &[&q_left_out]);

        // Read across the boundary from a stored week (Oct 22–25) into a week with
        // no stored page (Oct 26–27).
        let single_week = probe(root.path(), json!({"week": "20251019"})).unwrap();
        let range = probe(
            root.path(),
            json!({"day_from": "2025-10-22", "day_to": "2025-10-27"}),
        )
        .unwrap();

        assert_eq!(
            range["range"],
            json!({"start": "20251022", "end": "20251027"})
        );
        assert!(range["next_cursor"].is_null());
        assert!(
            range.get("activities").is_none(),
            "range omits activity rows"
        );
        assert!(range.get("memories").is_none());
        assert!(!range.to_string().contains("LEFT_OUT_QUOTE"));
        assert!(!range.to_string().contains("SUNDAY_OUTSIDE_RANGE"));
        assert!(!range.to_string().contains("HIDDEN_ACTIVITY_TITLE"));

        let days = range["days"].as_array().unwrap();
        assert_eq!(days.len(), 6);

        // Oct 22: stored week page + Gap Y2 quote attribution + identical day link.
        let oct22 = &days[0];
        assert_eq!(oct22["day"], "20251022");
        assert_eq!(oct22["state"], "memory");
        assert_eq!(oct22["link"], single_week["days"][3]["link"]);
        assert_eq!(
            oct22["memory"],
            "Came in for the afternoon play (14:00:00 - 15:54:00)"
        );
        assert_eq!(oct22["activities_total"], 3);
        let quotes = oct22["said"].as_array().unwrap();
        assert_eq!(quotes.len(), 2);
        assert_eq!(quotes[0]["quote"], "Not for my hand.");
        assert_eq!(quotes[0]["activity"], "Heard that the Earl had died");
        assert!(
            quotes[0]["link"]
                .as_str()
                .unwrap()
                .starts_with("https://go.solstone.app/j#")
        );
        assert_eq!(quotes[1]["quote"], "Leave him his death.");
        assert_eq!(quotes[1]["activity"], "Spoke of an earl dead in the Tower");
        assert!(!oct22.to_string().contains("Quiet aside."));

        // Oct 23 (in stored week, no activities): has state and link, no memory or said.
        assert_eq!(days[1]["day"], "20251023");
        assert_eq!(days[1]["state"], "nothing_shared");
        assert_eq!(days[1]["link"], single_week["days"][4]["link"]);
        assert!(days[1].get("memory").is_none());
        assert!(days[1].get("said").is_none());
        assert_eq!(days[1]["activities_total"], 0);

        // Oct 26 (no stored week page, has an activity): no invented state, no said,
        // still gets day link, memory and activity count.
        let oct26 = &days[4];
        assert_eq!(oct26["day"], "20251026");
        assert!(
            oct26.get("state").is_none(),
            "no invented state without a week page"
        );
        assert!(oct26.get("said").is_none());
        assert_eq!(oct26["memory"], "Morning rehearsal (09:00:00 - 09:30:00)");
        assert_eq!(oct26["activities_total"], 1);
        let oct26_sealed = oct26["link"].as_str().unwrap().split_once('#').unwrap().1;
        assert_eq!(
            solstone_core_journal_link::open(root.path(), oct26_sealed),
            Ok(solstone_core_journal_link::Place::Day {
                day: "20251026".into()
            })
        );

        // Oct 27 (no stored week page, no activities): no state, no memory, still has link.
        let oct27 = &days[5];
        assert_eq!(oct27["day"], "20251027");
        assert!(oct27.get("state").is_none());
        assert!(oct27.get("memory").is_none());
        assert_eq!(oct27["activities_total"], 0);

        // Audit log records day_from, day_to and week targets.
        let activity = page(root.path());
        let entry = &activity.entries[0];
        let req_args = &entry.request.as_ref().unwrap().arguments;
        assert_eq!(req_args["day_from"], "20251022");
        assert_eq!(req_args["day_to"], "20251027");
        let targets = &entry.result.as_ref().unwrap().targets;
        assert_eq!(
            targets,
            &vec![
                "calendar_week:20251026".to_owned(),
                "week:20251019".to_owned()
            ]
        );
    }

    #[test]
    fn range_mode_does_not_disclose_a_withheld_body_only_day_without_a_week_page() {
        let root = journal("solstone-week-range-body-hide-");
        whole(root.path());
        let before = probe(
            root.path(),
            json!({"day_from": "20250310", "day_to": "20250312"}),
        )
        .unwrap();
        write_raw(
            root.path(),
            "chronicle/20250311/import.apple_health/090000_300/body.jsonl",
            "{}\n",
        );
        let after = probe(
            root.path(),
            json!({"day_from": "20250310", "day_to": "20250312"}),
        )
        .unwrap();
        assert_eq!(before, after, "a withheld body day changes nothing");
    }

    #[test]
    fn range_mode_pages_by_day_count_and_byte_budget_and_binds_cursors() {
        let root = journal("solstone-week-range-paging-");
        whole(root.path());
        write_raw(
            root.path(),
            "facets/work/facet.json",
            &json!({"id": "123e4567-e89b-42d3-a456-426614174000", "title": "Work", "description": "Work"}).to_string(),
        );
        write_raw(
            root.path(),
            "facets/work/activities/20250101.jsonl",
            &(json!({"id": "a1", "title": "New Year morning walk", "created_at": 100, "segments": ["080000_600"]}).to_string()
                + "\n"),
        );
        write_raw(
            root.path(),
            "facets/work/activities/20250415.jsonl",
            &(json!({"id": "a2", "title": "Spring review", "created_at": 200, "segments": ["100000_900"]}).to_string()
                + "\n"),
        );

        // 105 days via public probe: 100 on page 1, 5 on page 2.
        let p1 = probe(
            root.path(),
            json!({"day_from": "2025-01-01", "day_to": "2025-04-15"}),
        )
        .unwrap();
        assert_eq!(p1["days"].as_array().unwrap().len(), 100);
        assert_eq!(p1["days"][0]["day"], "20250101");
        assert_eq!(p1["days"][99]["day"], "20250410");
        let cursor = p1["next_cursor"].as_str().unwrap().to_owned();

        // Format normalization on page 2 (YYYYMMDD vs YYYY-MM-DD) keeps cursor valid.
        let p2 = probe(
            root.path(),
            json!({"day_from": "20250101", "day_to": "20250415", "cursor": cursor}),
        )
        .unwrap();
        assert_eq!(p2["days"].as_array().unwrap().len(), 5);
        assert_eq!(p2["days"][0]["day"], "20250411");
        assert_eq!(p2["days"][4]["day"], "20250415");
        assert_eq!(
            p2["days"][4]["memory"],
            "Spring review (10:00:00 - 10:15:00)"
        );
        assert!(p2["next_cursor"].is_null());

        // Audit logs a fingerprint for cursor, never the raw token.
        let latest = &page(root.path()).entries[0];
        let latest_args = &latest.request.as_ref().unwrap().arguments;
        assert!(latest_args["cursor"].is_string());
        assert_ne!(latest_args["cursor"].as_str().unwrap(), cursor);

        // Cursor rejects mismatched range, mismatched include, tampered bytes, or
        // a changed permission generation.
        for bad in [
            json!({"day_from": "20250101", "day_to": "20250416", "cursor": cursor}),
            json!({"day_from": "20250101", "day_to": "20250415", "include": ["entities"], "cursor": cursor}),
            json!({"day_from": "20250101", "day_to": "20250415", "cursor": "tampered"}),
        ] {
            assert_eq!(probe(root.path(), bad), Err(McpProbeError::Unavailable));
        }

        // Byte-budget pagination via internal helper: always emits at least 1 row
        // even when max_bytes is tiny, and never drops or duplicates days.
        let decision = evaluate_connection_read(root.path(), CONNECTION);
        let crate::permissions::PermissionDecision::Snapshot(snapshot) = decision else {
            panic!("expected snapshot");
        };
        let principal = DispatchPrincipal {
            connection: CONNECTION,
            agent_identity: CONNECTION,
        };
        let mut seen = Vec::new();
        let mut next: Option<String> = None;
        let mut pages = 0;
        loop {
            let read = super::project_range_with_limits(
                root.path(),
                "20250101",
                "20250105",
                next.as_deref(),
                principal,
                &snapshot,
                &BTreeSet::new(),
                100,
                1, // forces 1 day per page without wedging
            )
            .unwrap();
            pages += 1;
            for row in read.value["days"].as_array().unwrap() {
                seen.push(row["day"].as_str().unwrap().to_owned());
            }
            next = read.value["next_cursor"].as_str().map(str::to_owned);
            if next.is_none() {
                break;
            }
        }
        assert_eq!(pages, 5);
        assert_eq!(
            seen,
            vec!["20250101", "20250102", "20250103", "20250104", "20250105"]
        );
    }

    #[test]
    fn range_mode_omits_days_after_today_and_returns_empty_for_future_ranges() {
        let root = journal("solstone-week-range-future-");
        whole(root.path());
        let owner_zone = solstone_core_journal_config::owner_zone(root.path());
        let today = jiff::Timestamp::now().to_zoned_datetime(owner_zone).date();
        let yesterday = today.yesterday().unwrap();
        let tomorrow = today.tomorrow().unwrap();
        let next_week = today + jiff::Span::new().days(7);

        let partial = probe(
            root.path(),
            json!({
                "day_from": solstone_core_time::day_key(yesterday),
                "day_to": solstone_core_time::day_key(next_week),
            }),
        )
        .unwrap();
        assert_eq!(
            partial["range"],
            json!({
                "start": solstone_core_time::day_key(yesterday),
                "end": solstone_core_time::day_key(today),
            })
        );
        let partial_days: Vec<&str> = partial["days"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| d["day"].as_str().unwrap())
            .collect();
        assert_eq!(
            partial_days,
            vec![
                solstone_core_time::day_key(yesterday),
                solstone_core_time::day_key(today),
            ]
        );
        assert!(partial["next_cursor"].is_null());

        let future = probe(
            root.path(),
            json!({
                "day_from": solstone_core_time::day_key(tomorrow),
                "day_to": solstone_core_time::day_key(next_week),
            }),
        )
        .unwrap();
        assert_eq!(future["days"], json!([]));
        assert!(future["next_cursor"].is_null());
        assert_eq!(page(root.path()).entries[0].outcome, RecordedOutcome::Empty);
    }

    #[test]
    fn range_mode_include_works_across_pages_and_respects_kind_permissions() {
        let root = journal("solstone-week-range-include-");
        grant(
            root.path(),
            &["transcripts", "facets", "entities", "body"],
            ReadScope::WholeJournal,
        );
        write_raw(
            root.path(),
            "facets/work/facet.json",
            &json!({"id": "123e4567-e89b-42d3-a456-426614174000", "title": "Work", "description": "Work"}).to_string(),
        );
        write_raw(
            root.path(),
            "facets/work/activities/20250309.jsonl",
            &(json!({
                "id": "m1",
                "title": "Design review",
                "created_at": 100,
                "segments": ["090000_600"],
                "participation": [{"name": "Alice", "role": "attendee"}]
            })
            .to_string()
                + "\n"),
        );
        // Sleep recorded on 2025-03-08 waking on 2025-03-09: proves page 2 (starting
        // on 2025-03-09) prepends yesterday when reading body totals.
        write_raw(
            root.path(),
            "chronicle/20250308/import.apple_health/220000_300/body.jsonl",
            &(json!({
                "v": 1,
                "id": "sleep-1",
                "kind": "experience",
                "source": "apple_health",
                "type": "HKCategoryTypeIdentifierSleepAnalysis",
                "label": "night",
                "experience": "sleep",
                "start": "2025-03-08T22:00:00Z",
                "end": "2025-03-09T06:00:00Z",
                "fields": {"total_sleep_duration": 27000}
            })
            .to_string()
                + "\n"),
        );

        let decision = evaluate_connection_read(root.path(), CONNECTION);
        let crate::permissions::PermissionDecision::Snapshot(snapshot) = decision else {
            panic!("expected snapshot");
        };
        let principal = DispatchPrincipal {
            connection: CONNECTION,
            agent_identity: CONNECTION,
        };
        let include: BTreeSet<_> = [
            solstone_core_indexer_query::AdmittedCategory::Body,
            solstone_core_indexer_query::AdmittedCategory::Entities,
            solstone_core_indexer_query::AdmittedCategory::Places,
        ]
        .into_iter()
        .collect();

        // Force 1 day per page so 2025-03-09 lands on page 2.
        let p1 = super::project_range_with_limits(
            root.path(),
            "20250308",
            "20250309",
            None,
            principal,
            &snapshot,
            &include,
            1,
            super::MAX_SPAN_PAGE_BYTES,
        )
        .unwrap();
        let cursor = p1.value["next_cursor"].as_str().unwrap();
        let p2 = super::project_range_with_limits(
            root.path(),
            "20250308",
            "20250309",
            Some(cursor),
            principal,
            &snapshot,
            &include,
            1,
            super::MAX_SPAN_PAGE_BYTES,
        )
        .unwrap();
        let day = &p2.value["days"][0];
        assert_eq!(day["day"], "20250309");
        assert_eq!(day["summary"]["entities"]["count"], 1);
        assert_eq!(day["summary"]["entities"]["people"], json!(["Alice"]));
        assert_eq!(day["summary"]["body"]["nights"][0]["asleep_seconds"], 27000);
        // Connection lacks `places`, so summary carries a permission note.
        assert!(day["summary"]["places"]["note"].is_string());
        assert!(p2.value["next_cursor"].is_null());

        // Reordering `include` in the request still accepts the same cursor.
        let reordered = probe(
            root.path(),
            json!({
                "day_from": "20250308",
                "day_to": "20250309",
                "include": ["places", "entities", "body"],
                "cursor": cursor,
            }),
        )
        .unwrap();
        assert_eq!(reordered["days"][0]["day"], "20250309");
    }

    #[test]
    fn range_mode_keeps_markup_inert_and_fails_closed_on_malformed_activity() {
        let root = journal("solstone-week-range-safety-");
        whole(root.path());
        write_raw(
            root.path(),
            "facets/work/facet.json",
            &json!({"id": "123e4567-e89b-42d3-a456-426614174000", "title": "Work", "description": "Work"}).to_string(),
        );
        let title = "open [link](https://example.test) <img src=x>";
        write_raw(
            root.path(),
            "facets/work/activities/20250309.jsonl",
            &(json!({"id": "a1", "title": title, "created_at": 100,"segments":["090000_300"]})
                .to_string()
                + "\n"),
        );
        owner_speech(
            root.path(),
            "20250309",
            "090000_300",
            "hello [x](https://example.test)",
        );
        let q = said_item(
            "s1",
            &said_key("20250309", "work", "a1", "hello [x](https://example.test)"),
            "20250309",
            "hello [x](https://example.test)",
            "sol://facets/work/activities/20250309#a1",
        );
        write_raw(
            root.path(),
            "reflections/weekly/20250309.json",
            &document("20250309", &[], &format!("[{q}]")),
        );

        let res = probe(
            root.path(),
            json!({"day_from": "20250309", "day_to": "20250309"}),
        )
        .unwrap();
        assert!(!active_markup(res["days"][0]["memory"].as_str().unwrap()));
        assert!(!active_markup(
            res["days"][0]["said"][0]["quote"].as_str().unwrap()
        ));
        assert!(!active_markup(
            res["days"][0]["said"][0]["activity"].as_str().unwrap()
        ));

        // Malformed activity file fails closed.
        write_raw(
            root.path(),
            "facets/work/activities/20250310.jsonl",
            "not json\n",
        );
        assert_eq!(
            probe(
                root.path(),
                json!({"day_from": "20250309", "day_to": "20250310"})
            ),
            Err(McpProbeError::Unavailable)
        );
    }

    #[test]
    fn get_week_entities_daily_cap_owner_exclusion_people_roster_and_co_occurrence() {
        use crate::permissions::PermissionDecision;
        use solstone_core_indexer_query::AdmittedCategory;
        use std::collections::BTreeMap;

        let root = journal("solstone-week-people-roster-");
        grant(
            root.path(),
            &["transcripts", "facets", "entities", "profile_pics"],
            ReadScope::WholeJournal,
        );

        let facet_a = "123e4567-e89b-42d3-a456-426614174000";
        let facet_b = "123e4567-e89b-42d3-a456-426614174001";
        write_raw(
            root.path(),
            "facets/work/facet.json",
            &json!({"id": facet_a, "title": "Work", "description": "Work"}).to_string(),
        );
        write_raw(
            root.path(),
            "facets/home/facet.json",
            &json!({"id": facet_b, "title": "Home", "description": "Home"}).to_string(),
        );

        // Principal (owner), non-Person, blocked, and valid Person entities.
        write_raw(
            root.path(),
            "entities/owner_self/entity.json",
            &json!({"id": "owner_self", "name": "Owner Person", "type": "Person", "is_principal": true}).to_string(),
        );
        write_raw(
            root.path(),
            "facets/work/entities/owner_self/entity.json",
            &json!({"entity_id": "owner_self"}).to_string(),
        );
        for (id, name, kind, blocked, facets) in [
            ("alice", "Alice", "Person", false, vec!["work", "home"]),
            ("bob", "Bob", "Person", false, vec!["work"]),
            ("photo_only", "Photo Only", "Person", false, vec!["home"]),
            ("screen_only", "Screen Only", "Person", false, vec!["work"]),
            (
                "mention_only",
                "Mention Only",
                "Person",
                false,
                vec!["work"],
            ),
            ("blocked_p", "Blocked Person", "Person", true, vec!["work"]),
            ("cat_gib", "Gib", "Animal", false, vec!["home"]),
        ] {
            write_raw(
                root.path(),
                &format!("entities/{id}/entity.json"),
                &json!({"id": id, "name": name, "type": kind, "blocked": blocked}).to_string(),
            );
            for f in facets {
                write_raw(
                    root.path(),
                    &format!("facets/{f}/entities/{id}/entity.json"),
                    &json!({"entity_id": id}).to_string(),
                );
            }
        }

        // Photo vs imported screenshot segments on 20250309.
        write_raw(
            root.path(),
            "chronicle/20250309/import.image/120000_0/image_transcript.md",
            "Group portrait",
        );
        write_raw(
            root.path(),
            "chronicle/20250309/import.image/130000_0/screenshot_transcript.md",
            "App window",
        );

        // Shared cross-facet moment on 20250309 (same stream + segment) must count ONCE.
        let shared_meeting = json!({
            "id": "m1",
            "title": "Planning",
            "stream": "talk",
            "segments": ["090000_600"],
            "created_at": 100,
            "participation": [
                {"name": "Owner Person", "entity_id": "owner_self", "role": "attendee"},
                {"name": "Alice", "entity_id": "alice", "role": "attendee"},
                {"name": "Bob", "entity_id": "bob", "role": "heard"},
                {"name": "Mention Only", "entity_id": "mention_only", "role": "mentioned"},
                {"name": "Blocked Person", "entity_id": "blocked_p", "role": "attendee"},
                {"name": "Speaker 1", "role": "heard"},
            ]
        });
        let shot_act = json!({
            "id": "photo_screen_decoy",
            "title": "Screenshot",
            "stream": "import.image",
            "segments": ["130000_0"],
            "created_at": 200,
            "participation": [
                {"name": "Screen Only", "entity_id": "screen_only", "role": "visible"}
            ]
        });
        write_raw(
            root.path(),
            "facets/work/activities/20250309.jsonl",
            &format!("{}\n{}\n", shared_meeting, shot_act),
        );

        let home_copy = json!({
            "id": "m1_home",
            "title": "Planning",
            "stream": "talk",
            "segments": ["090000_600"],
            "created_at": 100,
            "participation": [
                {"name": "Alice", "entity_id": "alice", "role": "attendee"},
                {"name": "Bob", "entity_id": "bob", "role": "heard"},
            ]
        });
        let real_photo = json!({
            "id": "img_real",
            "title": "Portrait",
            "stream": "import.image",
            "segments": ["120000_0"],
            "created_at": 300,
            "participation": [
                {"name": "Alice", "entity_id": "alice", "role": "visible"},
                {"name": "Photo Only", "entity_id": "photo_only", "role": "visible"},
                {"name": "Gib", "entity_id": "cat_gib", "role": "visible"},
            ]
        });
        write_raw(
            root.path(),
            "facets/home/activities/20250309.jsonl",
            &format!("{}\n{}\n", home_copy, real_photo),
        );

        // Day 20250310: 15 distinct non-owner people + owner (verifies cap > 12 & owner excluded).
        let mut day10_parts =
            vec![json!({"name": "Owner Person", "entity_id": "owner_self", "role": "attendee"})];
        for i in 1..=15 {
            day10_parts.push(json!({"name": format!("Guest {i:02}"), "role": "attendee"}));
        }
        write_raw(
            root.path(),
            "facets/work/activities/20250310.jsonl",
            &format!(
                "{}\n",
                json!({
                    "id": "d10",
                    "title": "Town Hall",
                    "stream": "talk",
                    "segments": ["100000_600"],
                    "created_at": 400,
                    "participation": day10_parts,
                })
            ),
        );

        // Day 20250311: 55 non-owner people (verifies cap = 50 + more: true).
        let day11_parts: Vec<Value> = (1..=55)
            .map(|i| json!({"name": format!("Crowd {i:02}"), "role": "attendee"}))
            .collect();
        write_raw(
            root.path(),
            "facets/work/activities/20250311.jsonl",
            &format!(
                "{}\n",
                json!({
                    "id": "d11",
                    "title": "Festival",
                    "stream": "talk",
                    "segments": ["110000_600"],
                    "created_at": 500,
                    "participation": day11_parts,
                })
            ),
        );

        // Range page 1 (2 days) returns top-level `people` and `co_occurrence` for full 3-day range.
        let snapshot = match evaluate_connection_read(root.path(), CONNECTION) {
            PermissionDecision::Snapshot(s) => s,
            other => panic!("expected snapshot, got {other:?}"),
        };
        let principal = DispatchPrincipal {
            connection: CONNECTION,
            agent_identity: CONNECTION,
        };
        let include = BTreeSet::from([AdmittedCategory::Entities]);
        let p1 = super::project_range_with_limits(
            root.path(),
            "20250309",
            "20250311",
            None,
            principal,
            &snapshot,
            &include,
            2,
            super::MAX_SPAN_PAGE_BYTES,
        )
        .unwrap();

        let compact = super::compact_people(
            root.path(),
            principal,
            &snapshot,
            "20250309",
            "20250311",
            Some("20250311"),
            2200,
        )
        .unwrap();
        let compact = compact.value;
        assert!(compact.to_string().len() <= 2200);
        assert!(compact.get("days").is_none());
        assert_eq!(compact["people_truncated"], true);
        assert_eq!(compact["co_occurrence_truncated"], true);
        let ids: BTreeSet<_> = compact["people"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["id"].as_str().unwrap())
            .collect();
        for edge in compact["co_occurrence"].as_array().unwrap() {
            for field in ["a", "b"] {
                assert!(ids.contains(edge[field].as_str().unwrap()));
            }
        }

        // Day 20250309: Owner excluded, Alice + Bob present (count 2).
        let d09 = &p1.value["days"][0]["summary"]["entities"];
        assert_eq!(d09["count"], 2);
        assert_eq!(d09["people"], json!(["Alice", "Bob"]));
        assert!(d09.get("more").is_none());

        // Day 20250310: 15 non-owner people fit under cap 50 without truncation.
        let d10 = &p1.value["days"][1]["summary"]["entities"];
        assert_eq!(d10["count"], 15);
        assert_eq!(d10["people"].as_array().unwrap().len(), 15);
        assert!(d10.get("more").is_none());
        assert!(!d10.to_string().contains("Owner Person"));

        // Top-level roster on page 1:
        let people_arr = p1.value["people"].as_array().unwrap();
        let find_person = |id: &str| people_arr.iter().find(|p| p["id"] == id);
        let alice = find_person("alice").expect("alice in roster");
        assert_eq!(alice["days"], 1);
        assert_eq!(alice["activities"], 1);
        assert_eq!(alice["in_photo_days"], 1);
        assert_eq!(alice["in_photo_activities"], 1);
        assert!(alice["reference"].is_string());
        assert!(alice["link"].is_string());

        let bob = find_person("bob").expect("bob in roster");
        assert_eq!(bob["days"], 1);
        assert_eq!(bob["activities"], 1);
        assert!(bob.get("in_photo_days").is_none());

        let photo_only = find_person("photo_only").expect("photo-only person in roster");
        assert_eq!(photo_only["days"], 0);
        assert_eq!(photo_only["activities"], 0);
        assert_eq!(photo_only["in_photo_days"], 1);
        assert_eq!(photo_only["in_photo_activities"], 1);
        assert_eq!(photo_only["first_day"], "20250309");

        // Owner, blocked, non-Person, mentioned, screen-only, unnamed voices are excluded.
        for excluded in [
            "owner_self",
            "blocked_p",
            "cat_gib",
            "mention_only",
            "screen_only",
        ] {
            assert!(
                find_person(excluded).is_none(),
                "{excluded} leaked into people roster"
            );
        }
        assert!(!p1.value["people"].to_string().contains("Speaker 1"));

        // Co-occurrence has (alice, bob) counted ONCE across the deduplicated cross-facet moment,
        // and NO edge for photo_only.
        let co = p1.value["co_occurrence"].as_array().unwrap();
        let ab = co
            .iter()
            .find(|e| e["a"] == "alice" && e["b"] == "bob")
            .expect("alice-bob co-occurrence");
        assert_eq!(ab["activities"], 1);
        assert_eq!(ab["days"], 1);
        assert!(
            !co.iter()
                .any(|e| e["a"] == "photo_only" || e["b"] == "photo_only")
        );

        // Page 2 omits top-level people/co_occurrence and verifies 55-person day cap at 50 + more: true.
        let cursor = p1.value["next_cursor"].as_str().unwrap();
        let p2 = super::project_range_with_limits(
            root.path(),
            "20250309",
            "20250311",
            Some(cursor),
            principal,
            &snapshot,
            &include,
            2,
            super::MAX_SPAN_PAGE_BYTES,
        )
        .unwrap();
        assert!(p2.value.get("people").is_none());
        assert!(p2.value.get("co_occurrence").is_none());
        let d11 = &p2.value["days"][0]["summary"]["entities"];
        assert_eq!(d11["count"], 55);
        assert_eq!(d11["people"].as_array().unwrap().len(), 50);
        assert_eq!(d11["more"], true);

        // Single-week mode also includes top-level people/co_occurrence and splits in_photo on activities[].
        let week_res = probe(
            root.path(),
            json!({"week": "20250309", "include": ["entities"]}),
        )
        .unwrap();
        assert!(week_res["people"].is_array());
        assert!(week_res["co_occurrence"].is_array());
        let acts = week_res["activities"].as_array().unwrap();
        let portrait_act = acts
            .iter()
            .find(|a| a["title"] == "Portrait")
            .expect("portrait activity in week");
        assert_eq!(portrait_act["in_photo"], json!(["Alice", "Photo Only"]));
        assert_eq!(portrait_act["on_screen"], json!([]));
        let planning_act = acts
            .iter()
            .find(|a| a["title"] == "Planning")
            .expect("planning activity in week");
        assert_eq!(planning_act["participants"], json!(["Alice"]));
        assert_eq!(planning_act["heard"], json!(["Bob"]));
        let screenshot_act = acts
            .iter()
            .find(|a| a["title"] == "Screenshot")
            .expect("screenshot activity in week");
        assert_eq!(screenshot_act["in_photo"], json!([]));
        assert_eq!(screenshot_act["on_screen"], json!(["Screen Only"]));

        // Subset-facet isolation on build_people_range_summary: granting only `work` must not
        // disclose `home`-only photo_only person or `home` facet id.
        let scoped_snapshot = crate::permissions::ConnectionReadSnapshot {
            categories: [AdmittedCategory::Facets, AdmittedCategory::Entities]
                .into_iter()
                .collect(),
            scope: solstone_core_indexer_query::ConnectionScope::ChosenFacets {
                ids: [facet_a.to_owned()].into_iter().collect(),
            },
            generation: snapshot.generation,
            places_precision: None,
        };
        let mut cache = BTreeMap::new();
        let owner = crate::people_view::OwnerIdentity::load(root.path());
        let scoped_summary = crate::people_view::build_people_range_summary(
            root.path(),
            principal,
            &scoped_snapshot,
            &[(facet_a.to_owned(), "work".to_owned())],
            "20250309",
            "20250309",
            &owner,
            &mut cache,
        )
        .unwrap();
        let scoped_json = serde_json::to_string(&scoped_summary.people).unwrap();
        assert!(!scoped_json.contains("photo_only"));
        assert!(!scoped_json.contains(facet_b));
        assert!(scoped_summary.people.iter().any(|p| p["id"] == "alice"));

        // Missing Entities permission omits top-level people/co_occurrence and returns day note.
        grant(
            root.path(),
            &["transcripts", "facets"],
            ReadScope::WholeJournal,
        );
        let no_ent = probe(
            root.path(),
            json!({"day_from": "20250309", "day_to": "20250309", "include": ["entities"]}),
        )
        .unwrap();
        let unavailable = probe(root.path(),json!({"day_from":"20250309","day_to":"20250311","include":["entities"],"compact":true})).unwrap();
        assert_eq!(unavailable["unavailable_kind"], "entities");
        assert!(unavailable.get("people").is_none());
        assert!(no_ent.get("people").is_none());
        assert!(no_ent.get("co_occurrence").is_none());
        assert!(no_ent["days"][0]["summary"]["entities"]["note"].is_string());
    }

    #[test]
    fn get_week_and_wire_cleanup_hide_trashed_person_and_restore_on_untrash() {
        let root = journal("solstone-week-trashed-");
        grant(
            root.path(),
            &["transcripts", "facets", "entities"],
            ReadScope::WholeJournal,
        );
        let facet_id = "123e4567-e89b-42d3-a456-426614174000";
        write_raw(
            root.path(),
            "facets/work/facet.json",
            &json!({"id": facet_id, "title": "Work", "description": "Work"}).to_string(),
        );
        write_raw(
            root.path(),
            "entities/alice/entity.json",
            &json!({"id": "alice", "name": "Alice", "type": "Person"}).to_string(),
        );
        write_raw(
            root.path(),
            "facets/work/entities/alice/entity.json",
            &json!({"entity_id": "alice"}).to_string(),
        );
        // Trashed person is recorded in entities/retired.json without a live folder.
        write_raw(
            root.path(),
            "entities/retired.json",
            &json!({
                "ids": {
                    "trashed_bob": {"state": "deleted", "dir": "trashed_bob", "name": "Trashed Bob"}
                }
            })
            .to_string(),
        );
        let act = json!({
            "id": "sync_1",
            "title": "Team Sync",
            "stream": "talk",
            "segments": ["090000_600"],
            "created_at": 100,
            "participation": [
                {"name": "Alice", "entity_id": "alice", "role": "attendee"},
                {"name": "Trashed Bob", "entity_id": "trashed_bob", "role": "attendee"},
                {"name": "Anne", "entity_id": "anne", "role": "attendee"}
            ]
        });
        write_raw(
            root.path(),
            "facets/work/activities/20250309.jsonl",
            &format!("{act}\n"),
        );

        let week = probe(
            root.path(),
            json!({"week": "20250309", "include": ["entities"]}),
        )
        .unwrap();
        let sync = week["activities"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["title"] == "Team Sync")
            .unwrap();
        // Trashed Bob is hidden in both activities[].participants and people roster;
        // unretired historical slug "anne" stays visible.
        assert_eq!(sync["participants"], json!(["Alice", "Anne"]));
        let roster_ids: Vec<&str> = week["people"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|p| p["id"].as_str())
            .collect();
        assert!(roster_ids.contains(&"alice"));
        assert!(!roster_ids.contains(&"trashed_bob"));

        // Wire cleanup also removes Trashed Bob while preserving Alice and Anne.
        let owner = crate::people_view::OwnerIdentity::load(root.path());
        let cleaned = crate::tools::activities::clean_activity_record_for_wire_with_owner(
            act.as_object().unwrap().clone(),
            Some(&owner),
        );
        let wire_names: Vec<&str> = cleaned["participation"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|e| e["name"].as_str())
            .collect();
        assert_eq!(wire_names, vec!["Alice", "Anne"]);

        // Restoring Trashed Bob into live entities/ immediately makes them reappear.
        write_raw(
            root.path(),
            "entities/trashed_bob/entity.json",
            &json!({"id": "trashed_bob", "name": "Trashed Bob", "type": "Person"}).to_string(),
        );
        write_raw(
            root.path(),
            "facets/work/entities/trashed_bob/entity.json",
            &json!({"entity_id": "trashed_bob"}).to_string(),
        );
        let restored = probe(
            root.path(),
            json!({"week": "20250309", "include": ["entities"]}),
        )
        .unwrap();
        let sync2 = restored["activities"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["title"] == "Team Sync")
            .unwrap();
        assert_eq!(
            sync2["participants"],
            json!(["Alice", "Trashed Bob", "Anne"])
        );
        let restored_ids: Vec<&str> = restored["people"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|p| p["id"].as_str())
            .collect();
        assert!(restored_ids.contains(&"trashed_bob"));
    }

    #[test]
    fn range_body_totals_emit_pure_held_span_and_month_totals_with_split_nights_and_hides() {
        use solstone_core_format::content::body_hidden_days::{
            hidden_days_bytes, hidden_days_path,
        };

        let root = journal("solstone-week-body-totals-");
        let p = root.path();
        write_raw(
            p,
            "config/journal.json",
            &json!({"identity": {"timezone": "UTC"}}).to_string(),
        );
        write_raw(
            p,
            "facets/work/facet.json",
            &json!({"id": "123e4567-e89b-42d3-a456-426614174000", "title": "Work", "description": "work"}).to_string(),
        );
        write_raw(
            p,
            "streams/import.apple_health.json",
            &json!({
                "name": "import.apple_health", "kind": "import", "host": null, "platform": null,
                "created_at": 1, "last_day": null, "last_segment": null, "seq": 1
            })
            .to_string(),
        );

        let write_body = |day: &str, seg: &str, rows: &[Value]| {
            let text = rows
                .iter()
                .map(Value::to_string)
                .collect::<Vec<_>>()
                .join("\n");
            write_raw(
                p,
                &format!("chronicle/{day}/import.apple_health/{seg}/body.jsonl"),
                &format!("{text}\n"),
            );
        };

        // 20241231 (look-back day before range): its movement/readings must NOT
        // enter 20250101..20250228 totals, while its sleep waking on 20250101 MUST.
        write_body(
            "20241231",
            "060000_300",
            &[
                json!({"v":1,"id":"prev-steps","kind":"count","source":"apple_health","type":"HKQuantityTypeIdentifierStepCount","label":"step count","value":"99999","unit":"count","start":"2024-12-31T08:00:00Z","end":"2024-12-31T09:00:00Z"}),
                json!({"v":1,"id":"prev-rhr","kind":"reading","source":"apple_health","type":"HKQuantityTypeIdentifierRestingHeartRate","label":"resting heart rate","value":"99","unit":"count/min","start":"2024-12-31T07:00:00Z"}),
                json!({"v":1,"id":"sleep-jan1","kind":"experience","source":"apple_health","type":"HKCategoryTypeIdentifierSleepAnalysis","experience":"sleep","label":"sleep","start":"2024-12-31T23:00:00Z","end":"2025-01-01T07:00:00Z"}),
                json!({"v":1,"id":"sleep-jan1-s1","kind":"stage","source":"apple_health","type":"HKCategoryTypeIdentifierSleepAnalysis","of":"sleep-jan1","label":"asleep core","start":"2024-12-31T23:00:00Z","end":"2025-01-01T07:00:00Z"}),
            ],
        );

        // 20250101: movement + readings + second recorder ("Watch").
        write_body(
            "20250101",
            "060000_300",
            &[
                json!({"v":1,"id":"j1-steps","kind":"count","source":"apple_health","type":"HKQuantityTypeIdentifierStepCount","label":"step count","value":"12000","unit":"count","start":"2025-01-01T09:00:00Z","end":"2025-01-01T10:00:00Z"}),
                json!({"v":1,"id":"j1-dist","kind":"count","source":"apple_health","type":"HKQuantityTypeIdentifierDistanceWalkingRunning","label":"distance walking running","value":"9.5","unit":"km","start":"2025-01-01T09:00:00Z","end":"2025-01-01T10:00:00Z"}),
                json!({"v":1,"id":"j1-kcal","kind":"count","source":"apple_health","type":"HKQuantityTypeIdentifierActiveEnergyBurned","label":"active energy burned","value":"550","unit":"kcal","start":"2025-01-01T09:00:00Z","end":"2025-01-01T10:00:00Z"}),
                json!({"v":1,"id":"j1-rhr","kind":"reading","source":"apple_health","type":"HKQuantityTypeIdentifierRestingHeartRate","label":"resting heart rate","value":"60","unit":"count/min","start":"2025-01-01T07:00:00Z"}),
                json!({"v":1,"id":"j1-hr1","kind":"reading","source":"apple_health","type":"HKQuantityTypeIdentifierHeartRate","label":"heart rate","value":"55","unit":"count/min","start":"2025-01-01T06:30:00Z"}),
                json!({"v":1,"id":"j1-hr2","kind":"reading","source":"apple_health","type":"HKQuantityTypeIdentifierHeartRate","label":"heart rate","value":"142","unit":"count/min","start":"2025-01-01T14:00:00Z"}),
                json!({"v":1,"id":"j1-hrv","kind":"reading","source":"apple_health","type":"HKQuantityTypeIdentifierHeartRateVariabilitySDNN","label":"heart rate variability sdnn","value":"48","unit":"ms","start":"2025-01-01T06:45:00Z"}),
                // Separate recorder must stay separate.
                json!({"v":1,"id":"j1-watch-steps","kind":"count","source":"apple_health","by":"Watch","type":"HKQuantityTypeIdentifierStepCount","label":"step count","value":"3000","unit":"count","start":"2025-01-01T11:00:00Z","end":"2025-01-01T11:30:00Z"}),
            ],
        );

        // 20250102: split night (two sleep sessions waking on 20250102: 4h + 2h = 6h = 21600s)
        // plus overlapping step observations (uncombinable_days = 1).
        write_body(
            "20250102",
            "060000_300",
            &[
                json!({"v":1,"id":"j2-steps-a","kind":"count","source":"apple_health","type":"HKQuantityTypeIdentifierStepCount","label":"step count","value":"1000","unit":"count","start":"2025-01-02T09:00:00Z","end":"2025-01-02T10:00:00Z"}),
                json!({"v":1,"id":"j2-steps-b","kind":"count","source":"apple_health","type":"HKQuantityTypeIdentifierStepCount","label":"step count","value":"1500","unit":"count","start":"2025-01-02T09:30:00Z","end":"2025-01-02T10:30:00Z"}),
                json!({"v":1,"id":"sleep-jan2-a","kind":"experience","source":"apple_health","type":"HKCategoryTypeIdentifierSleepAnalysis","experience":"sleep","label":"sleep","start":"2025-01-02T00:00:00Z","end":"2025-01-02T04:00:00Z"}),
                json!({"v":1,"id":"sleep-jan2-a-s","kind":"stage","source":"apple_health","type":"HKCategoryTypeIdentifierSleepAnalysis","of":"sleep-jan2-a","label":"asleep deep","start":"2025-01-02T00:00:00Z","end":"2025-01-02T04:00:00Z"}),
                json!({"v":1,"id":"sleep-jan2-b","kind":"experience","source":"apple_health","type":"HKCategoryTypeIdentifierSleepAnalysis","experience":"sleep","label":"sleep","start":"2025-01-02T05:00:00Z","end":"2025-01-02T07:00:00Z"}),
                json!({"v":1,"id":"sleep-jan2-b-s","kind":"stage","source":"apple_health","type":"HKCategoryTypeIdentifierSleepAnalysis","of":"sleep-jan2-b","label":"asleep rem","start":"2025-01-02T05:00:00Z","end":"2025-01-02T07:00:00Z"}),
            ],
        );

        // 20250103: hidden day — neither its steps nor a night started on it may appear.
        write_body(
            "20250103",
            "060000_300",
            &[
                json!({"v":1,"id":"j3-steps","kind":"count","source":"apple_health","type":"HKQuantityTypeIdentifierStepCount","label":"step count","value":"77777","unit":"count","start":"2025-01-03T09:00:00Z","end":"2025-01-03T10:00:00Z"}),
                json!({"v":1,"id":"sleep-hidden","kind":"experience","source":"apple_health","type":"HKCategoryTypeIdentifierSleepAnalysis","experience":"sleep","label":"sleep","start":"2025-01-03T23:00:00Z","end":"2025-01-04T07:00:00Z"}),
                json!({"v":1,"id":"sleep-hidden-s","kind":"stage","source":"apple_health","type":"HKCategoryTypeIdentifierSleepAnalysis","of":"sleep-hidden","label":"asleep core","start":"2025-01-03T23:00:00Z","end":"2025-01-04T07:00:00Z"}),
            ],
        );
        let hidden_path = hidden_days_path(p);
        fs::create_dir_all(hidden_path.parent().unwrap()).unwrap();
        fs::write(
            &hidden_path,
            hidden_days_bytes(&BTreeSet::from(["20250103".to_owned()])),
        )
        .unwrap();

        // 20250215: second month data.
        write_body(
            "20250215",
            "060000_300",
            &[
                json!({"v":1,"id":"f15-steps","kind":"count","source":"apple_health","type":"HKQuantityTypeIdentifierStepCount","label":"step count","value":"4000","unit":"count","start":"2025-02-15T10:00:00Z","end":"2025-02-15T11:00:00Z"}),
                json!({"v":1,"id":"f15-rhr","kind":"reading","source":"apple_health","type":"HKQuantityTypeIdentifierRestingHeartRate","label":"resting heart rate","value":"64","unit":"count/min","start":"2025-02-15T07:00:00Z"}),
                json!({"v":1,"id":"f15-hr","kind":"reading","source":"apple_health","type":"HKQuantityTypeIdentifierHeartRate","label":"heart rate","value":"52","unit":"count/min","start":"2025-02-15T06:00:00Z"}),
                json!({"v":1,"id":"f15-hrv","kind":"reading","source":"apple_health","type":"HKQuantityTypeIdentifierHeartRateVariabilitySDNN","label":"heart rate variability sdnn","value":"61","unit":"ms","start":"2025-02-15T06:15:00Z"}),
            ],
        );

        grant(
            p,
            &["transcripts", "facets", "body"],
            ReadScope::WholeJournal,
        );

        let range = probe(
            p,
            json!({"day_from": "20250101", "day_to": "20250228", "include": ["body"]}),
        )
        .unwrap();
        let totals = range["body_totals"]
            .as_array()
            .expect("page 1 range get_week includes body_totals");
        assert_eq!(totals.len(), 2, "two recorders stay separate: {totals:?}");

        let primary = totals
            .iter()
            .find(|r| r["source"] == "Apple Health · imported" && r["recorded_by"].is_null())
            .expect("primary recorder");
        // Hidden day (77777) and look-back day (99999) are excluded; uncombinable 20250102 counted separately.
        assert_eq!(primary["steps"]["total"], json!(16000.0));
        assert_eq!(primary["steps"]["days"], json!(2));
        assert_eq!(primary["steps"]["min"], json!(4000.0));
        assert_eq!(primary["steps"]["min_day"], json!("20250215"));
        assert_eq!(primary["steps"]["max"], json!(12000.0));
        assert_eq!(primary["steps"]["max_day"], json!("20250101"));
        assert_eq!(primary["steps"]["uncombinable_days"], json!(1));
        assert_eq!(primary["distance_m"]["total"], json!(9500.0));
        assert_eq!(primary["active_energy_kcal"]["total"], json!(550.0));
        // Sleep: 20250101 (28800s, started on look-back 20241231) + 20250102 split night (21600s) = 50400s across 2 nights.
        assert_eq!(primary["sleep"]["nights"], json!(2));
        assert_eq!(primary["sleep"]["asleep_seconds"], json!(50400));
        assert_eq!(primary["sleep"]["min_asleep_seconds"], json!(21600));
        assert_eq!(primary["sleep"]["min_day"], json!("20250102"));
        assert_eq!(primary["sleep"]["max_asleep_seconds"], json!(28800));
        assert_eq!(primary["sleep"]["max_day"], json!("20250101"));
        assert_eq!(primary["sleep"]["split_nights"], json!(1));
        // RHR: pure held sum (60 + 64 = 124) + count (2) + min/max with dates.
        assert_eq!(primary["resting_heart_rate_bpm"]["sum"], json!(124.0));
        assert_eq!(primary["resting_heart_rate_bpm"]["count"], json!(2));
        assert_eq!(primary["resting_heart_rate_bpm"]["days"], json!(2));
        assert_eq!(primary["resting_heart_rate_bpm"]["min"], json!(60.0));
        assert_eq!(
            primary["resting_heart_rate_bpm"]["min_day"],
            json!("20250101")
        );
        assert_eq!(primary["resting_heart_rate_bpm"]["max"], json!(64.0));
        assert_eq!(
            primary["resting_heart_rate_bpm"]["max_day"],
            json!("20250215")
        );
        // HR & HRV bounds.
        assert_eq!(primary["heart_rate_bpm"]["count"], json!(3));
        assert_eq!(primary["heart_rate_bpm"]["min"], json!(52.0));
        assert_eq!(primary["heart_rate_bpm"]["min_day"], json!("20250215"));
        assert_eq!(primary["heart_rate_bpm"]["max"], json!(142.0));
        assert_eq!(primary["heart_rate_bpm"]["max_day"], json!("20250101"));
        assert_eq!(primary["hrv_sdnn_ms"]["count"], json!(2));
        assert_eq!(primary["hrv_sdnn_ms"]["min"], json!(48.0));
        assert_eq!(primary["hrv_sdnn_ms"]["max"], json!(61.0));

        // Monthly breakdown holds both 2025-01 and 2025-02.
        let months = primary["by_month"].as_array().unwrap();
        assert_eq!(months.len(), 2);
        assert_eq!(months[0]["month"], json!("2025-01"));
        assert_eq!(months[0]["steps"]["total"], json!(12000.0));
        assert_eq!(months[0]["sleep"]["nights"], json!(2));
        assert_eq!(months[0]["sleep"]["asleep_seconds"], json!(50400));
        assert_eq!(months[1]["month"], json!("2025-02"));
        assert_eq!(months[1]["steps"]["total"], json!(4000.0));

        let watch = totals
            .iter()
            .find(|r| r["recorded_by"] == "Watch")
            .expect("Watch recorder kept separate");
        assert_eq!(watch["steps"]["total"], json!(3000.0));

        // Zero interpretive keys anywhere in body_totals.
        fn has_forbidden_key(v: &Value) -> bool {
            const FORBIDDEN: &[&str] = &[
                "mean",
                "avg",
                "average",
                "median",
                "trend",
                "baseline",
                "score",
                "days_over_10k",
            ];
            match v {
                Value::Object(map) => {
                    map.keys().any(|k| {
                        let low = k.to_lowercase();
                        FORBIDDEN.iter().any(|word| low.contains(word))
                    }) || map.values().any(has_forbidden_key)
                }
                Value::Array(arr) => arr.iter().any(has_forbidden_key),
                _ => false,
            }
        }
        assert!(
            !has_forbidden_key(&range["body_totals"]),
            "body_totals must contain held values only: {}",
            range["body_totals"]
        );

        // Single-week mode omits body_totals to stay lean.
        let single = probe(p, json!({"week": "20250101", "include": ["body"]})).unwrap();
        assert!(single.get("body_totals").is_none());

        // Page 2 (continuation cursor) omits body_totals while page 1 carries it.
        let decision = evaluate_connection_read(p, CONNECTION);
        let crate::permissions::PermissionDecision::Snapshot(snapshot) = decision else {
            panic!("expected granted snapshot");
        };
        let principal = DispatchPrincipal {
            connection: CONNECTION,
            agent_identity: CONNECTION,
        };
        let include = BTreeSet::from([super::AdmittedCategory::Body]);
        let page1 = super::project_range_with_limits(
            p,
            "20250101",
            "20250228",
            None,
            principal,
            &snapshot,
            &include,
            1,
            super::MAX_SPAN_PAGE_BYTES,
        )
        .unwrap();
        assert!(page1.value.get("body_totals").is_some());
        let cursor = page1.value["next_cursor"].as_str().unwrap().to_owned();
        let page2 = super::project_range_with_limits(
            p,
            "20250101",
            "20250228",
            Some(&cursor),
            principal,
            &snapshot,
            &include,
            1,
            super::MAX_SPAN_PAGE_BYTES,
        )
        .unwrap();
        assert!(page2.value.get("body_totals").is_none());

        // Compact: only days holding body data, each just day, link and body,
        // with the same held values (split night intact) and the same totals.
        let compact = probe(
            p,
            json!({"day_from": "20250101", "day_to": "20250228", "include": ["body"], "compact": true}),
        )
        .unwrap();
        let rows = compact["days"].as_array().unwrap();
        let row_days: Vec<&str> = rows.iter().map(|r| r["day"].as_str().unwrap()).collect();
        assert_eq!(
            row_days,
            vec!["20250101", "20250102", "20250215"],
            "{compact}"
        );
        for row in rows {
            let mut keys: Vec<&str> = row
                .as_object()
                .unwrap()
                .keys()
                .map(String::as_str)
                .collect();
            keys.sort_unstable();
            assert_eq!(keys, vec!["body", "day", "link"], "{row}");
            let full_day = range["days"]
                .as_array()
                .unwrap()
                .iter()
                .find(|d| d["day"] == row["day"])
                .unwrap();
            assert_eq!(row["body"], full_day["summary"]["body"]);
            assert_eq!(row["link"], full_day["link"]);
        }
        let split = rows[1]["body"]["nights"].as_array().unwrap();
        assert_eq!(
            split.len(),
            2,
            "a split night keeps both sessions: {split:?}"
        );
        assert_eq!(compact["body_totals"], range["body_totals"]);
        assert!(!has_forbidden_key(&compact));
        assert!(compact.get("experiences").is_none());
        assert!(
            compact.to_string().len() < range.to_string().len(),
            "compact rows are smaller than full day rows"
        );

        // Compact pages keep the byte and day bounds, and a cursor is bound to its mode.
        let compact_page = |cursor: Option<&str>| {
            super::project_range(
                p,
                "20250101",
                "20250228",
                cursor,
                principal,
                &snapshot,
                &include,
                super::RangePage {
                    max_days: 2,
                    max_bytes: super::MAX_SPAN_PAGE_BYTES,
                    compact: true,
                },
            )
        };
        let mut paged = Vec::new();
        let mut next: Option<String> = None;
        loop {
            let page = compact_page(next.as_deref()).unwrap();
            for row in page.value["days"].as_array().unwrap() {
                paged.push(row["day"].as_str().unwrap().to_owned());
            }
            match page.value["next_cursor"].as_str() {
                Some(cursor) => next = Some(cursor.to_owned()),
                None => break,
            }
        }
        assert_eq!(paged, vec!["20250101", "20250102", "20250215"]);
        assert!(
            compact_page(Some(&cursor)).is_err(),
            "a full-row cursor is refused"
        );

        // Compact is a date-range body series only.
        for refused in [
            json!({"week": "20250101", "include": ["body"], "compact": true}),
            json!({"day_from": "20250101", "day_to": "20250228", "compact": true}),
            json!({"day_from": "20250101", "day_to": "20250228", "include": ["body", "places"], "compact": true}),
            json!({"day_from": "20250101", "day_to": "20250228", "include": ["photos"], "compact": true}),
        ] {
            assert!(probe(p, refused.clone()).is_err(), "{refused}");
        }

        // Missing body permission omits body_totals completely.
        grant(p, &["transcripts", "facets"], ReadScope::WholeJournal);
        let no_body = probe(
            p,
            json!({"day_from": "20250101", "day_to": "20250228", "include": ["body"]}),
        )
        .unwrap();
        assert!(no_body.get("body_totals").is_none());
        let no_body_compact = probe(
            p,
            json!({"day_from": "20250101", "day_to": "20250228", "include": ["body"], "compact": true}),
        )
        .unwrap();
        assert_eq!(no_body_compact["days"], json!([]));
        assert!(no_body_compact.get("body_totals").is_none());
        assert_eq!(
            no_body_compact["body_note"],
            json!(crate::body_source::BODY_NOT_GRANTED)
        );
    }

    #[test]
    fn compact_body_series_returns_full_365_day_year_in_one_page_while_full_mode_still_caps_at_100()
    {
        let root = journal("solstone-week-compact-year-");
        let p = root.path();
        write_raw(
            p,
            "config/journal.json",
            &json!({"identity": {"timezone": "UTC"}}).to_string(),
        );
        write_raw(
            p,
            "facets/work/facet.json",
            &json!({"id": "123e4567-e89b-42d3-a456-426614174000", "title": "Work", "description": "work"}).to_string(),
        );
        write_raw(
            p,
            "streams/import.apple_health.json",
            &json!({
                "name": "import.apple_health", "kind": "import", "host": null, "platform": null,
                "created_at": 1, "last_day": null, "last_segment": null, "seq": 1
            })
            .to_string(),
        );

        let write_body = |day: &str, rows: &[Value]| {
            let text = rows
                .iter()
                .map(Value::to_string)
                .collect::<Vec<_>>()
                .join("\n");
            write_raw(
                p,
                &format!("chronicle/{day}/import.apple_health/060000_300/body.jsonl"),
                &format!("{text}\n"),
            );
        };

        // Steps across all 365 days of 2025 (~77 KiB compact, within MAX_SPAN_PAGE_BYTES = 96 KiB).
        let mut cur = jiff::civil::date(2025, 1, 1);
        let end = jiff::civil::date(2025, 12, 31);
        let mut expected_days = Vec::with_capacity(365);
        let mut idx = 0_u64;
        while cur <= end {
            let day = solstone_core_time::day_key(cur);
            let iso = cur.to_string();
            expected_days.push(day.clone());
            let rows = vec![json!({
                "v": 1,
                "id": format!("steps-{day}"),
                "kind": "count",
                "source": "apple_health",
                "type": "HKQuantityTypeIdentifierStepCount",
                "label": "step count",
                "value": (5000 + idx * 10).to_string(),
                "unit": "count",
                "start": format!("{iso}T09:00:00Z"),
                "end": format!("{iso}T10:00:00Z")
            })];
            write_body(&day, &rows);
            idx += 1;
            let Ok(next) = cur.tomorrow() else {
                break;
            };
            cur = next;
        }
        assert_eq!(expected_days.len(), 365);

        grant(
            p,
            &["transcripts", "facets", "body"],
            ReadScope::WholeJournal,
        );

        let compact = probe(
            p,
            json!({"day_from": "20250101", "day_to": "20251231", "include": ["body"], "compact": true}),
        )
        .unwrap();
        let compact_rows = compact["days"].as_array().unwrap();
        let compact_days: Vec<&str> = compact_rows
            .iter()
            .map(|r| r["day"].as_str().unwrap())
            .collect();
        assert_eq!(compact_days, expected_days);
        assert!(
            compact["next_cursor"].is_null(),
            "365-day compact body series within MAX_SPAN_PAGE_BYTES fits in one call"
        );
        assert!(
            serde_json::to_string(&compact).unwrap().len() <= super::MAX_SPAN_PAGE_BYTES + 1024
        );
        for row in compact_rows {
            let mut keys: Vec<&str> = row
                .as_object()
                .unwrap()
                .keys()
                .map(String::as_str)
                .collect();
            keys.sort_unstable();
            assert_eq!(keys, vec!["body", "day", "link"]);
        }
        let totals = compact["body_totals"].as_array().unwrap();
        assert_eq!(totals.len(), 1);
        assert_eq!(totals[0]["steps"]["days"], json!(365));

        // Full (non-compact) get_week remains capped at MAX_SPAN_PAGE_DAYS = 100.
        let full_bare = probe(p, json!({"day_from": "20250101", "day_to": "20251231"})).unwrap();
        assert_eq!(
            full_bare["days"].as_array().unwrap().len(),
            super::MAX_SPAN_PAGE_DAYS
        );
        assert!(full_bare["next_cursor"].is_string());

        let full_body = probe(
            p,
            json!({"day_from": "20250101", "day_to": "20251231", "include": ["body"]}),
        )
        .unwrap();
        assert!(full_body["days"].as_array().unwrap().len() <= super::MAX_SPAN_PAGE_DAYS);
        assert!(full_body["next_cursor"].is_string());

        // Without body permission, a 365-day compact read ends in one call with no cursor.
        grant(p, &["transcripts", "facets"], ReadScope::WholeJournal);
        let denied = probe(
            p,
            json!({"day_from": "20250101", "day_to": "20251231", "include": ["body"], "compact": true}),
        )
        .unwrap();
        assert_eq!(denied["days"], json!([]));
        assert!(denied["next_cursor"].is_null());
        assert!(denied.get("body_totals").is_none());
        assert_eq!(
            denied["body_note"],
            json!(crate::body_source::BODY_NOT_GRANTED)
        );

        // A sparse full-year compact read (data only late in the year) returns all held
        // days on page 1 instead of paging through empty 100-day windows.
        let sparse_root = journal("solstone-week-compact-sparse-");
        let sp = sparse_root.path();
        write_raw(
            sp,
            "config/journal.json",
            &json!({"identity": {"timezone": "UTC"}}).to_string(),
        );
        write_raw(
            sp,
            "facets/work/facet.json",
            &json!({"id": "123e4567-e89b-42d3-a456-426614174000", "title": "Work", "description": "work"}).to_string(),
        );
        write_raw(
            sp,
            "streams/import.apple_health.json",
            &json!({
                "name": "import.apple_health", "kind": "import", "host": null, "platform": null,
                "created_at": 1, "last_day": null, "last_segment": null, "seq": 1
            })
            .to_string(),
        );
        for day in ["20251115", "20251220"] {
            let iso = format!("{}-{}-{}", &day[..4], &day[4..6], &day[6..]);
            write_raw(
                sp,
                &format!("chronicle/{day}/import.apple_health/060000_300/body.jsonl"),
                &(json!({
                    "v": 1,
                    "id": format!("sparse-steps-{day}"),
                    "kind": "count",
                    "source": "apple_health",
                    "type": "HKQuantityTypeIdentifierStepCount",
                    "label": "step count",
                    "value": "7500",
                    "unit": "count",
                    "start": format!("{iso}T09:00:00Z"),
                    "end": format!("{iso}T10:00:00Z")
                })
                .to_string()
                    + "\n"),
            );
        }
        grant(
            sp,
            &["transcripts", "facets", "body"],
            ReadScope::WholeJournal,
        );
        let sparse = probe(
            sp,
            json!({"day_from": "20250101", "day_to": "20251231", "include": ["body"], "compact": true}),
        )
        .unwrap();
        let sparse_days: Vec<&str> = sparse["days"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["day"].as_str().unwrap())
            .collect();
        assert_eq!(sparse_days, vec!["20251115", "20251220"]);
        assert!(sparse["next_cursor"].is_null());
    }

    #[test]
    fn compact_body_series_paginates_at_max_span_page_bytes_for_dense_multi_source_histories() {
        let root = journal("solstone-week-compact-dense-");
        let p = root.path();
        write_raw(
            p,
            "config/journal.json",
            &json!({"identity": {"timezone": "UTC"}}).to_string(),
        );
        write_raw(
            p,
            "facets/work/facet.json",
            &json!({"id": "123e4567-e89b-42d3-a456-426614174000", "title": "Work", "description": "work"}).to_string(),
        );
        for (stream, kind) in [
            ("import.apple_health", "import"),
            ("import.oura", "import:oura"),
            ("import.garmin", "import:garmin"),
        ] {
            write_raw(
                p,
                &format!("streams/{stream}.json"),
                &json!({
                    "name": stream, "kind": kind, "host": null, "platform": null,
                    "created_at": 1, "last_day": null, "last_segment": null, "seq": 1
                })
                .to_string(),
            );
        }

        let write_stream_body = |day: &str, stream: &str, rows: &[Value]| {
            let text = rows
                .iter()
                .map(Value::to_string)
                .collect::<Vec<_>>()
                .join("\n");
            write_raw(
                p,
                &format!("chronicle/{day}/{stream}/060000_300/body.jsonl"),
                &format!("{text}\n"),
            );
        };

        // 120 dense days (2025-01-01..=2025-04-30) across all three body streams
        // so the compact payload comfortably exceeds MAX_SPAN_PAGE_BYTES (96 KiB).
        let start = jiff::civil::date(2025, 1, 1);
        let end = jiff::civil::date(2025, 4, 30);

        let write_night_for = |evening: jiff::civil::Date, morning: jiff::civil::Date| {
            let ev_day = solstone_core_time::day_key(evening);
            let ev_iso = evening.to_string();
            let mo_day = solstone_core_time::day_key(morning);
            let mo_iso = morning.to_string();
            let ah_sleep_id = format!("ah-sleep-{mo_day}");
            let ah = vec![
                json!({"v":1,"id":ah_sleep_id,"kind":"experience","source":"apple_health","by":"Apple Watch Ultra 2","type":"HKCategoryTypeIdentifierSleepAnalysis","experience":"sleep","label":"sleep","start":format!("{ev_iso}T23:00:00Z"),"end":format!("{mo_iso}T07:00:00Z")}),
                json!({"v":1,"id":format!("{ah_sleep_id}-d"),"kind":"stage","source":"apple_health","by":"Apple Watch Ultra 2","type":"HKCategoryValueSleepAnalysisAsleepDeep","of":ah_sleep_id,"label":"asleep deep","start":format!("{ev_iso}T23:00:00Z"),"end":format!("{mo_iso}T00:30:00Z")}),
                json!({"v":1,"id":format!("{ah_sleep_id}-c"),"kind":"stage","source":"apple_health","by":"Apple Watch Ultra 2","type":"HKCategoryValueSleepAnalysisAsleepCore","of":ah_sleep_id,"label":"asleep core","start":format!("{mo_iso}T00:30:00Z"),"end":format!("{mo_iso}T04:30:00Z")}),
                json!({"v":1,"id":format!("{ah_sleep_id}-r"),"kind":"stage","source":"apple_health","by":"Apple Watch Ultra 2","type":"HKCategoryValueSleepAnalysisAsleepREM","of":ah_sleep_id,"label":"asleep rem","start":format!("{mo_iso}T04:30:00Z"),"end":format!("{mo_iso}T06:30:00Z")}),
                json!({"v":1,"id":format!("{ah_sleep_id}-a"),"kind":"stage","source":"apple_health","by":"Apple Watch Ultra 2","type":"HKCategoryValueSleepAnalysisAwake","of":ah_sleep_id,"label":"awake","start":format!("{mo_iso}T06:30:00Z"),"end":format!("{mo_iso}T07:00:00Z")}),
            ];
            let oura = vec![json!({
                "v": 1,
                "id": format!("oura-sleep-{mo_day}"),
                "kind": "experience",
                "source": "oura",
                "by": "Oura Ring Gen 4",
                "type": "sleep",
                "experience": "sleep",
                "label": "sleep",
                "start": format!("{ev_iso}T23:05:00Z"),
                "end": format!("{mo_iso}T06:55:00Z"),
                "fields": {
                    "total_sleep_duration": 26400,
                    "deep_sleep_duration": 5400,
                    "light_sleep_duration": 14400,
                    "rem_sleep_duration": 6600,
                    "awake_time": 1200
                }
            })];
            let garmin = vec![json!({
                "v": 1,
                "id": format!("garmin-sleep-{mo_day}"),
                "kind": "experience",
                "source": "garmin",
                "by": "Garmin Forerunner 970",
                "type": "sleep",
                "experience": "sleep",
                "label": "sleep",
                "start": format!("{ev_iso}T23:10:00Z"),
                "end": format!("{mo_iso}T06:50:00Z"),
                "fields": {
                    "sleepTimeSeconds": 26100,
                    "deepSleepSeconds": 5100,
                    "lightSleepSeconds": 14400,
                    "remSleepSeconds": 6600,
                    "awakeSleepSeconds": 900
                }
            })];
            (ev_day, ah, oura, garmin)
        };

        let (prev_day, prev_ah, prev_oura, prev_garmin) =
            write_night_for(start.yesterday().unwrap(), start);
        write_stream_body(&prev_day, "import.apple_health", &prev_ah);
        write_stream_body(&prev_day, "import.oura", &prev_oura);
        write_stream_body(&prev_day, "import.garmin", &prev_garmin);

        let mut expected_days = Vec::with_capacity(120);
        let mut cur = start;
        let mut idx = 0_u64;
        while cur <= end {
            let day = solstone_core_time::day_key(cur);
            let iso = cur.to_string();
            expected_days.push(day.clone());

            let mut ah = vec![
                json!({"v":1,"id":format!("ah-steps-{day}"),"kind":"count","source":"apple_health","by":"Apple Watch Ultra 2","type":"HKQuantityTypeIdentifierStepCount","label":"step count","value":(9000 + idx).to_string(),"unit":"count","start":format!("{iso}T09:00:00Z"),"end":format!("{iso}T10:00:00Z")}),
                json!({"v":1,"id":format!("ah-dist-{day}"),"kind":"count","source":"apple_health","by":"Apple Watch Ultra 2","type":"HKQuantityTypeIdentifierDistanceWalkingRunning","label":"distance walking running","value":"7.4","unit":"km","start":format!("{iso}T09:00:00Z"),"end":format!("{iso}T10:00:00Z")}),
                json!({"v":1,"id":format!("ah-kcal-{day}"),"kind":"count","source":"apple_health","by":"Apple Watch Ultra 2","type":"HKQuantityTypeIdentifierActiveEnergyBurned","label":"active energy burned","value":"520","unit":"kcal","start":format!("{iso}T09:00:00Z"),"end":format!("{iso}T10:00:00Z")}),
                json!({"v":1,"id":format!("ah-rhr-{day}"),"kind":"reading","source":"apple_health","by":"Apple Watch Ultra 2","type":"HKQuantityTypeIdentifierRestingHeartRate","label":"resting heart rate","value":"58","unit":"count/min","at":format!("{iso}T07:05:00Z")}),
                json!({"v":1,"id":format!("ah-hrv-{day}"),"kind":"reading","source":"apple_health","by":"Apple Watch Ultra 2","type":"HKQuantityTypeIdentifierHeartRateVariabilitySDNN","label":"heart rate variability sdnn","value":"54","unit":"ms","at":format!("{iso}T07:10:00Z")}),
                json!({"v":1,"id":format!("ah-hr1-{day}"),"kind":"reading","source":"apple_health","by":"Apple Watch Ultra 2","type":"HKQuantityTypeIdentifierHeartRate","label":"heart rate","value":"52","unit":"count/min","at":format!("{iso}T06:30:00Z")}),
                json!({"v":1,"id":format!("ah-hr2-{day}"),"kind":"reading","source":"apple_health","by":"Apple Watch Ultra 2","type":"HKQuantityTypeIdentifierHeartRate","label":"heart rate","value":"148","unit":"count/min","at":format!("{iso}T17:30:00Z")}),
            ];
            let mut oura = vec![
                json!({"v":1,"id":format!("oura-act-{day}"),"kind":"dated","source":"oura","by":"Oura Ring Gen 4","type":"daily_activity","label":"daily activity","date":iso,"fields":{"steps":9100 + idx,"active_calories":505}}),
                json!({"v":1,"id":format!("oura-rhr-{day}"),"kind":"reading","source":"oura","by":"Oura Ring Gen 4","type":"resting_heart_rate","label":"resting heart rate","value":"57","unit":"count/min","at":format!("{iso}T07:00:00Z")}),
                json!({"v":1,"id":format!("oura-hrv-{day}"),"kind":"reading","source":"oura","by":"Oura Ring Gen 4","type":"hrv","label":"heart rate variability sdnn","value":"56","unit":"ms","at":format!("{iso}T07:02:00Z")}),
                json!({"v":1,"id":format!("oura-hr1-{day}"),"kind":"reading","source":"oura","by":"Oura Ring Gen 4","type":"heart_rate","label":"heart rate","value":"51","unit":"count/min","at":format!("{iso}T06:15:00Z")}),
                json!({"v":1,"id":format!("oura-hr2-{day}"),"kind":"reading","source":"oura","by":"Oura Ring Gen 4","type":"heart_rate","label":"heart rate","value":"144","unit":"count/min","at":format!("{iso}T17:25:00Z")}),
            ];
            let mut garmin = vec![
                json!({"v":1,"id":format!("garmin-act-{day}"),"kind":"dated","source":"garmin","by":"Garmin Forerunner 970","type":"daily_activity","label":"daily activity","date":iso,"fields":{"steps":9050 + idx,"activeKilocalories":515}}),
                json!({"v":1,"id":format!("garmin-rhr-{day}"),"kind":"reading","source":"garmin","by":"Garmin Forerunner 970","type":"resting_heart_rate","label":"resting heart rate","value":"59","unit":"count/min","at":format!("{iso}T07:03:00Z")}),
                json!({"v":1,"id":format!("garmin-hrv-{day}"),"kind":"reading","source":"garmin","by":"Garmin Forerunner 970","type":"hrv","label":"heart rate variability sdnn","value":"52","unit":"ms","at":format!("{iso}T07:06:00Z")}),
                json!({"v":1,"id":format!("garmin-hr1-{day}"),"kind":"reading","source":"garmin","by":"Garmin Forerunner 970","type":"heart_rate","label":"heart rate","value":"53","unit":"count/min","at":format!("{iso}T06:20:00Z")}),
                json!({"v":1,"id":format!("garmin-hr2-{day}"),"kind":"reading","source":"garmin","by":"Garmin Forerunner 970","type":"heart_rate","label":"heart rate","value":"150","unit":"count/min","at":format!("{iso}T17:35:00Z")}),
            ];
            if cur < end {
                let (_, mut next_ah, mut next_oura, mut next_garmin) =
                    write_night_for(cur, cur.tomorrow().unwrap());
                ah.append(&mut next_ah);
                oura.append(&mut next_oura);
                garmin.append(&mut next_garmin);
            }
            write_stream_body(&day, "import.apple_health", &ah);
            write_stream_body(&day, "import.oura", &oura);
            write_stream_body(&day, "import.garmin", &garmin);

            idx += 1;
            let Ok(next) = cur.tomorrow() else {
                break;
            };
            cur = next;
        }
        assert_eq!(expected_days.len(), 120);

        grant(
            p,
            &["transcripts", "facets", "body"],
            ReadScope::WholeJournal,
        );

        let mut seen_days = Vec::new();
        let mut cursor: Option<String> = None;
        let mut first_cursor: Option<String> = None;
        let mut pages = 0_usize;
        loop {
            let mut args = json!({
                "day_from": "20250101",
                "day_to": "20250430",
                "include": ["body"],
                "compact": true,
            });
            if let Some(ref tok) = cursor {
                args["cursor"] = json!(tok);
            }
            let page = probe(p, args).unwrap();
            pages += 1;
            let serialized_bytes = serde_json::to_string(&page).unwrap().len();
            assert!(
                serialized_bytes <= super::MAX_SPAN_PAGE_BYTES + 1024,
                "page {pages} exceeded soft MAX_SPAN_PAGE_BYTES ceiling: {serialized_bytes}"
            );
            if pages == 1 {
                let totals = page["body_totals"]
                    .as_array()
                    .expect("page 1 carries body_totals");
                assert_eq!(totals.len(), 3);
                for total in totals {
                    assert_eq!(total["steps"]["days"], json!(120));
                    assert_eq!(total["sleep"]["nights"], json!(120));
                }
            } else {
                assert!(
                    page.get("body_totals").is_none(),
                    "continuation page {pages} omits body_totals"
                );
            }
            let rows = page["days"].as_array().unwrap();
            assert!(!rows.is_empty(), "every page makes forward progress");
            for row in rows {
                seen_days.push(row["day"].as_str().unwrap().to_owned());
                // Every day keeps all three sources' movement, readings and look-back nights,
                // including the first day of every continuation page.
                assert_eq!(
                    row["body"]["movement"].as_array().unwrap().len(),
                    3,
                    "{row}"
                );
                assert_eq!(
                    row["body"]["readings"].as_array().unwrap().len(),
                    3,
                    "{row}"
                );
                assert_eq!(row["body"]["nights"].as_array().unwrap().len(), 3, "{row}");
            }
            match page["next_cursor"].as_str() {
                Some(tok) => {
                    if first_cursor.is_none() {
                        first_cursor = Some(tok.to_owned());
                    }
                    cursor = Some(tok.to_owned());
                }
                None => break,
            }
        }
        assert!(
            pages >= 2,
            "dense 3-source 120-day compact history must overflow MAX_SPAN_PAGE_BYTES across multiple pages"
        );
        assert_eq!(seen_days, expected_days);

        // Cursor minted in compact mode is refused in non-compact mode.
        let tok = first_cursor.expect("page 1 minted a continuation cursor");
        assert_eq!(
            probe(
                p,
                json!({
                    "day_from": "20250101",
                    "day_to": "20250430",
                    "include": ["body"],
                    "cursor": tok,
                })
            ),
            Err(McpProbeError::Unavailable)
        );
    }
}
