// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Interaction cadence and active-profile scans.

use std::collections::BTreeSet;
use std::path::Path;

use jiff::civil::Date;
use jiff::{Span, ZonedDateTime};
use serde_json::{Map, Value};
use solstone_core_facets::{
    activity_day_mentions, activity_value_or_empty, list_activity_day_stems,
    list_declared_facet_names, load_activity_records,
};

use crate::error::{ProfileError, ProfileResult};
use crate::types::{ActivitySourceRef, Cadence};

const CADENCE_WINDOW_DAYS: i64 = 90;
const RECENT_WINDOW_DAYS: i64 = 30;

pub(crate) fn compute_cadence(
    journal_root: &Path,
    entity_id: &str,
    include_mentions: bool,
    now: &ZonedDateTime,
) -> ProfileResult<(Cadence, Vec<ActivitySourceRef>)> {
    let roles = if include_mentions {
        ["attendee", "heard", "mentioned"].as_slice()
    } else {
        ["attendee", "heard"].as_slice()
    };
    let mut interaction_days = Vec::new();
    let mut sources = Vec::new();

    for (facet, day) in activity_window(journal_root, now, CADENCE_WINDOW_DAYS)? {
        let records = load_activity_records(journal_root, &facet, &day, false)
            .map_err(ProfileError::internal)?;
        for record in records {
            let record_id = activity_value_or_empty(record.get("id")).trim().to_owned();
            if record_id.is_empty() || !matches_participation(&record, entity_id, roles) {
                continue;
            }
            interaction_days.push(day.clone());
            sources.push(ActivitySourceRef {
                facet: facet.clone(),
                day: day.clone(),
                activity_id: record_id,
                field: "participation".to_owned(),
                created_at: record_created_at(&record),
            });
        }
    }

    let (last_corresponded, recent_correspondence_count_30d, corr_sources) =
        compute_correspondence(journal_root, entity_id, now)?;
    sources.extend(corr_sources);

    if interaction_days.is_empty() {
        sources.sort_by(|left, right| {
            (&left.day, &left.facet, &left.activity_id).cmp(&(
                &right.day,
                &right.facet,
                &right.activity_id,
            ))
        });
        sources.dedup_by(|a, b| {
            a.day == b.day && a.facet == b.facet && a.activity_id == b.activity_id
        });
        return Ok((
            Cadence {
                recent_interactions_count_30d: 0,
                last_seen: None,
                avg_interval_days: None,
                gone_quiet_since: None,
                last_corresponded,
                recent_correspondence_count_30d,
            },
            sources,
        ));
    }

    let distinct_days = interaction_days
        .iter()
        .cloned()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let last_seen = distinct_days
        .last()
        .expect("interaction days are non-empty")
        .clone();
    let recent_since = day_minus(now, RECENT_WINDOW_DAYS);
    let recent_interactions_count_30d = interaction_days
        .iter()
        .filter(|day| day.as_str() >= recent_since.as_str())
        .count() as i64;

    let (avg_interval_days, gone_quiet_since) = if distinct_days.len() >= 2 {
        let first = day_date(
            distinct_days
                .first()
                .expect("at least two distinct interaction days"),
        );
        let last = day_date(&last_seen);
        let average = f64::from(days_between(first, last)) / (distinct_days.len() - 1) as f64;
        let quiet_gap = days_between(last, day_date(&today_day(now)));
        let gone_quiet = (f64::from(quiet_gap) > average * 2.0).then_some(i64::from(quiet_gap));
        (Some(average), gone_quiet)
    } else {
        (None, None)
    };

    sources.sort_by(|left, right| {
        (&left.day, &left.facet, &left.activity_id).cmp(&(
            &right.day,
            &right.facet,
            &right.activity_id,
        ))
    });
    sources.dedup_by(|a, b| a.day == b.day && a.facet == b.facet && a.activity_id == b.activity_id);
    Ok((
        Cadence {
            recent_interactions_count_30d,
            last_seen: Some(last_seen),
            avg_interval_days,
            gone_quiet_since,
            last_corresponded,
            recent_correspondence_count_30d,
        },
        sources,
    ))
}

/// The last day this person spoke or met, however long ago: the later of the
/// last activity they took part in and the last recording their voice was taken
/// from. `in_window` is the activity day `compute_cadence` found, if any.
pub(crate) fn last_spoke_or_met(
    journal_root: &Path,
    entity_id: &str,
    in_window: Option<String>,
    now: &ZonedDateTime,
) -> ProfileResult<Option<String>> {
    let met = match in_window {
        Some(day) => Some(day),
        None => last_participation_day(journal_root, entity_id, now)?,
    };
    Ok(met.max(last_voice_day(journal_root, entity_id, now)))
}

fn last_participation_day(
    journal_root: &Path,
    entity_id: &str,
    now: &ZonedDateTime,
) -> ProfileResult<Option<String>> {
    let today = today_day(now);
    let plain_id = !entity_id.contains(['"', '\\']);
    let mut latest: Option<String> = None;
    for facet in list_declared_facet_names(journal_root).map_err(ProfileError::internal)? {
        for day in days_until(journal_root, &facet, &today)?.into_iter().rev() {
            if latest.as_ref().is_some_and(|best| day <= *best) {
                break;
            }
            if plain_id
                && !activity_day_mentions(journal_root, &facet, &day, &[entity_id])
                    .map_err(ProfileError::internal)?
            {
                continue;
            }
            let records = load_activity_records(journal_root, &facet, &day, false)
                .map_err(ProfileError::internal)?;
            if records.iter().any(|record| {
                !activity_value_or_empty(record.get("id")).trim().is_empty()
                    && matches_participation(record, entity_id, &["attendee", "heard"])
            }) {
                latest = Some(day);
                break;
            }
        }
    }
    Ok(latest)
}

/// A voice file that can't be read has no day to give; the activities still do.
fn last_voice_day(journal_root: &Path, entity_id: &str, now: &ZonedDateTime) -> Option<String> {
    let today = today_day(now);
    solstone_core_entity::load_entity_voiceprints_file(journal_root, entity_id)?
        .metadata
        .iter()
        .filter_map(|row| serde_json::from_str::<Value>(row).ok())
        .filter_map(|row| row.get("day").and_then(Value::as_str).map(str::to_owned))
        .filter(|day| solstone_core_time::parse_day(day).is_some() && *day <= today)
        .max()
}

fn compute_correspondence(
    journal_root: &Path,
    entity_id: &str,
    now: &ZonedDateTime,
) -> ProfileResult<(Option<String>, Option<i64>, Vec<ActivitySourceRef>)> {
    let facets = list_declared_facet_names(journal_root).map_err(ProfileError::internal)?;
    let today = today_day(now);
    let recent_since = day_minus(now, RECENT_WINDOW_DAYS);
    let mut latest_day: Option<String> = None;
    let mut recent_count = 0_i64;
    let mut sources = Vec::new();

    for facet in facets {
        for day in days_until(journal_root, &facet, &today)?.into_iter().rev() {
            if latest_day.as_ref().is_some_and(|best| day < *best)
                && day.as_str() < recent_since.as_str()
            {
                break;
            }
            if !entity_id.contains('"')
                && !entity_id.contains('\\')
                && !activity_day_mentions(
                    journal_root,
                    &facet,
                    &day,
                    &["\"corresponded\"", entity_id],
                )
                .map_err(ProfileError::internal)?
            {
                continue;
            }
            let records = load_activity_records(journal_root, &facet, &day, false)
                .map_err(ProfileError::internal)?;
            for record in records {
                let record_id = activity_value_or_empty(record.get("id")).trim().to_owned();
                if record_id.is_empty()
                    || !matches_participation(&record, entity_id, &["corresponded"])
                {
                    continue;
                }
                if latest_day.as_ref().is_none_or(|best| &day > best) {
                    latest_day = Some(day.clone());
                }
                if day.as_str() >= recent_since.as_str() {
                    recent_count += 1;
                }
                sources.push(ActivitySourceRef {
                    facet: facet.clone(),
                    day: day.clone(),
                    activity_id: record_id,
                    field: "participation".to_owned(),
                    created_at: record_created_at(&record),
                });
            }
        }
    }

    let recent_opt = latest_day.is_some().then_some(recent_count);
    Ok((latest_day, recent_opt, sources))
}

pub(crate) fn list_active_entity_ids(
    journal_root: &Path,
    window_days: i64,
    now: &ZonedDateTime,
) -> ProfileResult<Vec<String>> {
    let mut entity_ids = BTreeSet::new();
    for (facet, day) in activity_window(journal_root, now, window_days)? {
        let records = load_activity_records(journal_root, &facet, &day, false)
            .map_err(ProfileError::internal)?;
        for record in records {
            let Some(participation) = record.get("participation").and_then(Value::as_array) else {
                continue;
            };
            for entry in participation {
                let Some(entry) = entry.as_object() else {
                    continue;
                };
                if !matches!(
                    entry.get("role").and_then(Value::as_str),
                    Some("attendee" | "heard")
                ) {
                    continue;
                }
                if let Some(entity_id) = entry
                    .get("entity_id")
                    .and_then(Value::as_str)
                    .filter(|entity_id| !entity_id.is_empty())
                {
                    entity_ids.insert(entity_id.to_owned());
                }
            }
        }
    }
    Ok(entity_ids.into_iter().collect())
}

fn activity_window(
    journal_root: &Path,
    now: &ZonedDateTime,
    window_days: i64,
) -> ProfileResult<Vec<(String, String)>> {
    if window_days <= 0 {
        return Ok(Vec::new());
    }
    let facets = list_declared_facet_names(journal_root).map_err(ProfileError::internal)?;
    // A window from before the earliest representable date starts at the first
    // day there is.
    let since = Span::new()
        .try_days(window_days - 1)
        .ok()
        .and_then(|span| now.date().checked_sub(span).ok())
        .map(solstone_core_time::day_key);
    let mut window = Vec::new();
    for facet in facets {
        for day in days_until(journal_root, &facet, &today_day(now))? {
            if since.as_ref().is_none_or(|since| day >= *since) {
                window.push((facet.clone(), day));
            }
        }
    }
    Ok(window)
}

/// The days a facet has activities on, oldest first: none after `today`, and
/// no file whose name isn't a date.
fn days_until(journal_root: &Path, facet: &str, today: &str) -> ProfileResult<Vec<String>> {
    let mut days = list_activity_day_stems(journal_root, facet).map_err(ProfileError::internal)?;
    days.retain(|day| day.as_str() <= today && solstone_core_time::parse_day(day).is_some());
    Ok(days)
}

fn matches_participation(record: &Map<String, Value>, entity_id: &str, roles: &[&str]) -> bool {
    record
        .get("participation")
        .and_then(Value::as_array)
        .is_some_and(|entries| {
            entries.iter().any(|entry| {
                let Some(entry) = entry.as_object() else {
                    return false;
                };
                entry.get("entity_id").and_then(Value::as_str) == Some(entity_id)
                    && entry
                        .get("role")
                        .and_then(Value::as_str)
                        .is_some_and(|role| roles.contains(&role))
            })
        })
}

fn record_created_at(record: &Map<String, Value>) -> i64 {
    let Some(value) = record.get("created_at") else {
        return 0;
    };
    if value.is_null() || value == &Value::Bool(false) {
        return 0;
    }
    value
        .as_i64()
        .or_else(|| value.as_u64().and_then(|value| i64::try_from(value).ok()))
        .or_else(|| value.as_f64().map(|value| value as i64))
        .or_else(|| {
            value
                .as_str()
                .and_then(|value| value.trim().parse::<i64>().ok())
        })
        .unwrap_or(0)
}

/// Activity days are local days, so "today" is the local date of `now`.
fn today_day(now: &ZonedDateTime) -> String {
    solstone_core_time::day_key(now.date())
}

fn day_minus(now: &ZonedDateTime, days: i64) -> String {
    let date = now
        .date()
        .checked_sub(Span::new().days(days))
        .expect("the recent window starts on a representable day");
    solstone_core_time::day_key(date)
}

fn day_date(day: &str) -> Date {
    solstone_core_time::parse_day(day)
        .expect("activity window and activity filenames use valid calendar days")
}

/// Whole calendar days from `from` to `to`.
fn days_between(from: Date, to: Date) -> i32 {
    (to - from).get_days()
}

#[cfg(test)]
mod tests {
    use jiff::ZonedDateTime;
    use jiff::tz::{Offset, TimeZone};
    use serde_json::json;

    use super::{compute_cadence, day_minus, last_spoke_or_met, list_active_entity_ids, today_day};
    use crate::test_support::{journal, write_json, write_jsonl};

    fn utc(text: &str) -> ZonedDateTime {
        text.parse::<jiff::Timestamp>()
            .expect("timestamp")
            .to_zoned_datetime(TimeZone::UTC)
    }

    fn now() -> ZonedDateTime {
        utc("2026-04-10T12:00:00Z")
    }

    fn facet(root: &std::path::Path, name: &str, muted: bool) {
        write_json(
            root,
            &format!("facets/{name}/facet.json"),
            json!({"name":name,"muted":muted}),
        );
    }

    fn records(root: &std::path::Path, facet: &str, day: &str, rows: &[serde_json::Value]) {
        write_jsonl(
            root,
            &format!("facets/{facet}/activities/{day}.jsonl"),
            rows,
        );
    }

    fn interaction(id: &str, created_at: i64, entity_id: &str, role: &str) -> serde_json::Value {
        json!({"id":id,"created_at":created_at,"participation":[{"entity_id":entity_id,"role":role}]})
    }

    #[test]
    fn utc_day_math() {
        let boundary = utc("2026-01-01T00:00:00Z");
        assert_eq!(today_day(&boundary), "20260101");
        assert_eq!(day_minus(&boundary, 1), "20251231");
    }

    #[test]
    fn day_math_uses_the_local_date_of_the_instant() {
        // 00:30 UTC on Jan 1 is still Dec 31 at UTC-6.
        let evening = utc("2026-01-01T00:30:00Z").with_time_zone(TimeZone::fixed(
            Offset::from_seconds(-6 * 3600).expect("offset"),
        ));
        assert_eq!(today_day(&evening), "20251231");
        assert_eq!(day_minus(&evening, 1), "20251230");
    }

    #[test]
    fn cadence_zero_single_and_multi_day_cases() {
        let temporary = journal();
        facet(temporary.path(), "work", false);
        let (zero, zero_sources) =
            compute_cadence(temporary.path(), "pat", false, &now()).expect("zero cadence");
        assert_eq!(zero.recent_interactions_count_30d, 0);
        assert_eq!(zero.last_seen, None);
        assert!(zero_sources.is_empty());

        records(
            temporary.path(),
            "work",
            "20260408",
            &[interaction("single", 1, "pat", "attendee")],
        );
        let (single, _) =
            compute_cadence(temporary.path(), "pat", false, &now()).expect("single cadence");
        assert_eq!(single.last_seen.as_deref(), Some("20260408"));
        assert_eq!(single.avg_interval_days, None);
        assert_eq!(single.gone_quiet_since, None);

        records(
            temporary.path(),
            "work",
            "20260331",
            &[interaction("first", 2, "pat", "attendee")],
        );
        records(
            temporary.path(),
            "work",
            "20260405",
            &[interaction("middle", 3, "pat", "attendee")],
        );
        records(
            temporary.path(),
            "work",
            "20260410",
            &[interaction("last", 4, "pat", "attendee")],
        );
        let (multiple, sources) =
            compute_cadence(temporary.path(), "pat", false, &now()).expect("multi cadence");
        assert_eq!(multiple.recent_interactions_count_30d, 4);
        assert_eq!(multiple.last_seen.as_deref(), Some("20260410"));
        assert_eq!(multiple.avg_interval_days, Some(10.0 / 3.0));
        assert_eq!(multiple.gone_quiet_since, None);
        assert_eq!(
            sources
                .iter()
                .map(|source| source.activity_id.as_str())
                .collect::<Vec<_>>(),
            vec!["first", "middle", "single", "last"]
        );
    }

    #[test]
    fn cadence_uses_strict_quiet_threshold_and_distinct_days() {
        let temporary = journal();
        facet(temporary.path(), "work", false);
        records(
            temporary.path(),
            "work",
            "20260331",
            &[
                interaction("one", 1, "pat", "attendee"),
                interaction("two", 2, "pat", "attendee"),
                interaction("three", 3, "pat", "attendee"),
            ],
        );
        records(
            temporary.path(),
            "work",
            "20260405",
            &[interaction("four", 4, "pat", "attendee")],
        );
        let (boundary, _) =
            compute_cadence(temporary.path(), "pat", false, &now()).expect("boundary cadence");
        assert_eq!(boundary.recent_interactions_count_30d, 4);
        assert_eq!(boundary.avg_interval_days, Some(5.0));
        assert_eq!(boundary.gone_quiet_since, None);

        records(
            temporary.path(),
            "work",
            "20260403",
            &[interaction("five", 5, "pat", "attendee")],
        );
        let (quiet, _) =
            compute_cadence(temporary.path(), "pat", false, &now()).expect("quiet cadence");
        assert_eq!(quiet.last_seen.as_deref(), Some("20260405"));
        assert_eq!(quiet.avg_interval_days, Some(2.5));
        assert_eq!(quiet.gone_quiet_since, None);

        records(
            temporary.path(),
            "work",
            "20260402",
            &[interaction("quiet-last", 7, "quiet", "attendee")],
        );
        records(
            temporary.path(),
            "work",
            "20260331",
            &[
                interaction("one", 1, "pat", "attendee"),
                interaction("two", 2, "pat", "attendee"),
                interaction("three", 3, "pat", "attendee"),
                interaction("quiet-first", 8, "quiet", "attendee"),
            ],
        );
        let (gone_quiet, _) =
            compute_cadence(temporary.path(), "quiet", false, &now()).expect("quiet cadence");
        assert_eq!(gone_quiet.avg_interval_days, Some(2.0));
        assert_eq!(gone_quiet.gone_quiet_since, Some(8));

        records(
            temporary.path(),
            "work",
            "20260409",
            &[interaction("recent", 6, "other", "attendee")],
        );
        let active = list_active_entity_ids(temporary.path(), 30, &now()).expect("active IDs");
        assert_eq!(active, vec!["other", "pat", "quiet"]);
    }

    #[test]
    fn cadence_includes_mentions_only_when_requested_and_active_never_does() {
        let temporary = journal();
        facet(temporary.path(), "muted", true);
        records(
            temporary.path(),
            "muted",
            "20260410",
            &[interaction("mention", 1, "pat", "mentioned")],
        );
        let (without_mentions, _) =
            compute_cadence(temporary.path(), "pat", false, &now()).expect("cadence");
        let (with_mentions, _) =
            compute_cadence(temporary.path(), "pat", true, &now()).expect("cadence");
        assert_eq!(without_mentions.recent_interactions_count_30d, 0);
        assert_eq!(with_mentions.recent_interactions_count_30d, 1);
        assert!(
            list_active_entity_ids(temporary.path(), 30, &now())
                .expect("active IDs")
                .is_empty()
        );
    }

    #[test]
    fn cadence_counts_heard_for_both_modes_and_active_while_visible_counts_for_neither() {
        let temporary = journal();
        facet(temporary.path(), "muted", true);
        records(
            temporary.path(),
            "muted",
            "20260410",
            &[
                interaction("heard_act", 1, "pat", "heard"),
                interaction("vis_act", 2, "vis", "visible"),
            ],
        );
        let (without_mentions, _) =
            compute_cadence(temporary.path(), "pat", false, &now()).expect("cadence");
        let (with_mentions, _) =
            compute_cadence(temporary.path(), "pat", true, &now()).expect("cadence");
        assert_eq!(without_mentions.recent_interactions_count_30d, 1);
        assert_eq!(with_mentions.recent_interactions_count_30d, 1);
        assert_eq!(
            list_active_entity_ids(temporary.path(), 30, &now()).expect("active IDs"),
            vec!["pat"]
        );

        let (vis_without, _) =
            compute_cadence(temporary.path(), "vis", false, &now()).expect("cadence");
        let (vis_with, _) =
            compute_cadence(temporary.path(), "vis", true, &now()).expect("cadence");
        assert_eq!(vis_without.recent_interactions_count_30d, 0);
        assert_eq!(vis_with.recent_interactions_count_30d, 0);
    }

    #[test]
    fn cadence_tracks_corresponded_separately_across_multi_year_history_without_inflating_last_seen()
     {
        let temporary = journal();
        facet(temporary.path(), "work", false);
        records(
            temporary.path(),
            "work",
            "20210914",
            &[
                interaction("old_mail", 1, "elena", "corresponded"),
                interaction("old_only", 2, "marco", "corresponded"),
            ],
        );
        records(
            temporary.path(),
            "work",
            "20260409",
            &[interaction("recent_mail", 3, "elena", "corresponded")],
        );
        let (cadence, sources) =
            compute_cadence(temporary.path(), "elena", false, &now()).expect("cadence");
        assert_eq!(cadence.last_seen, None);
        assert_eq!(cadence.recent_interactions_count_30d, 0);
        assert_eq!(cadence.last_corresponded.as_deref(), Some("20260409"));
        assert_eq!(cadence.recent_correspondence_count_30d, Some(1));
        assert_eq!(sources.len(), 1);

        let (marco_cadence, marco_sources) =
            compute_cadence(temporary.path(), "marco", false, &now()).expect("marco cadence");
        assert_eq!(marco_cadence.last_seen, None);
        assert_eq!(marco_cadence.last_corresponded.as_deref(), Some("20210914"));
        assert_eq!(marco_cadence.recent_correspondence_count_30d, Some(0));
        assert_eq!(marco_sources.len(), 1);
    }

    /// A file whose name is no date, or is a day to come, says nothing.
    #[test]
    fn only_days_there_have_been_are_read() {
        let temporary = journal();
        let root = temporary.path();
        facet(root, "work", false);
        let met = [interaction("met", 1, "elena", "attendee")];
        for day in ["20250231", "20260411", "20990101"] {
            records(root, "work", day, &met);
        }
        let all = |days: i64| list_active_entity_ids(root, days, &now()).expect("active");
        let last = || last_spoke_or_met(root, "elena", None, &now()).expect("day");
        assert_eq!((all(36_500), last()), (Vec::new(), None));
        for (day, active) in [("20250228", 0), ("20260311", 0), ("20260312", 1)] {
            records(root, "work", day, &met);
            assert_eq!(all(30).len(), active, "{day}");
            assert_eq!(last().as_deref(), Some(day));
        }
        let (cadence, sources) = compute_cadence(root, "elena", false, &now()).expect("cadence");
        assert_eq!(cadence.last_seen.as_deref(), Some("20260312"));
        assert_eq!(sources.len(), 2);
    }

    #[test]
    fn a_window_that_cannot_be_read_is_an_error() {
        let temporary = journal();
        let root = temporary.path();
        facet(root, "work", false);
        std::fs::write(root.join("facets/work/activities"), b"a file, not a folder").unwrap();
        assert!(list_active_entity_ids(root, 30, &now()).is_err());
        assert!(compute_cadence(root, "elena", false, &now()).is_err());
    }

    #[test]
    fn last_spoke_or_met_reads_past_the_window_and_counts_a_recorded_voice() {
        let temporary = journal();
        let root = temporary.path();
        facet(root, "home", false);
        facet(root, "work", false);
        records(
            root,
            "work",
            "20210914",
            &[interaction("met", 1, "elena", "attendee")],
        );
        records(
            root,
            "home",
            "20220301",
            &[interaction("heard", 2, "elena", "heard")],
        );
        records(
            root,
            "home",
            "20230105",
            &[
                interaction("mail", 3, "elena", "corresponded"),
                interaction("said", 4, "elena", "mentioned"),
            ],
        );
        let last = |in_window: Option<&str>| {
            last_spoke_or_met(root, "elena", in_window.map(str::to_owned), &now()).expect("day")
        };
        assert_eq!(last(None).as_deref(), Some("20220301"));

        write_json(
            root,
            "entities/elena/entity.json",
            json!({"id":"elena","name":"Elena","type":"Person"}),
        );
        let encoder = solstone_core_entity::EncoderIdentity {
            id: "test".into(),
            sha256: "a".repeat(64),
            width: 256,
        };
        let sample = |day: &str| solstone_core_entity::VoiceprintItem {
            embedding: vec![1.; 256],
            metadata: json!({"day":day, "stream":"mic", "stream_layout":"named", "segment_key":"120000_300",
                "source":"audio", "sentence_id":1, "added_at":"2026-11-16T12:00:00Z"}),
        };
        // One day is after `now`, as a computer's wrong clock leaves it.
        let samples = [sample("20240610"), sample("20230620"), sample("20990101")];
        solstone_core_entity::save_voiceprints_batch(root, "elena", &samples, &encoder)
            .expect("samples");
        assert_eq!(last(None).as_deref(), Some("20240610"));
        assert_eq!(last(Some("20260401")).as_deref(), Some("20260401"));
        assert_eq!(
            last_spoke_or_met(root, "nobody", None, &now()).expect("day"),
            None
        );
    }
}
