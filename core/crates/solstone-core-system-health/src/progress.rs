// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::Deserialize;
use serde::de::{self, Deserializer, MapAccess, SeqAccess, Visitor};
use solstone_core_journal_io::visit_health_log_with_report;

use crate::event::{HealthEvent, RunLogRecord};
use crate::read::read_day_records;
use crate::{FoldRead, HealthError, HealthLogSource, SegmentIdentity, SegmentProgress};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProgressKind {
    Dispatch,
    Complete,
    Fail,
    Capped,
    NotRecommended,
}

#[derive(Debug, Clone)]
struct ProgressRecord {
    ts: i64,
    sequence: usize,
    kind: ProgressKind,
    use_id: Option<String>,
}

pub fn read_segment_progress<S: HealthLogSource>(
    source: &S,
    day: &str,
) -> Result<FoldRead<BTreeMap<SegmentIdentity, SegmentProgress>>, HealthError> {
    let mut paths = source.health_log_paths(day)?;
    paths.sort();
    let mut accumulator = SegmentProgressAccumulator::default();
    let mut malformed_line_count = 0;
    for path in paths {
        malformed_line_count += visit_health_log_with_report(&path, |bytes, _| {
            let row: SegmentProgressRow<'_> = serde_json::from_slice(bytes)?;
            accumulator.push_row(row);
            Ok(())
        })?;
    }
    Ok(FoldRead {
        value: accumulator.finish(),
        malformed_line_count,
    })
}

/// Backlog-only segment progress fold that skips JSON parsing for non-segment
/// health rows (rows containing neither `"segment"` nor a `\u` escape) without
/// reporting `malformed_line_count`.
pub fn read_segment_progress_for_backlog<S: HealthLogSource>(
    source: &S,
    day: &str,
) -> Result<BTreeMap<SegmentIdentity, SegmentProgress>, HealthError> {
    let mut paths = source.health_log_paths(day)?;
    paths.sort();
    let mut accumulator = SegmentProgressAccumulator::default();
    for path in paths {
        let _ = visit_health_log_with_report(&path, |bytes, _| {
            if !contains_ascii_needle(bytes, b"segment") && !contains_ascii_needle(bytes, br"\u") {
                return Ok(());
            }
            let row: SegmentProgressRow<'_> = serde_json::from_slice(bytes)?;
            accumulator.push_row(row);
            Ok(())
        })?;
    }
    Ok(accumulator.finish())
}

fn contains_ascii_needle(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

#[derive(Default)]
struct SegmentProgressAccumulator {
    latest_sense: BTreeMap<SegmentIdentity, (i64, Option<String>)>,
    sense_completions: BTreeMap<SegmentIdentity, Vec<i64>>,
    latest_change: BTreeMap<SegmentIdentity, (i64, Option<String>)>,
    records: BTreeMap<SegmentIdentity, BTreeMap<String, Vec<ProgressRecord>>>,
    unconfigured: BTreeMap<SegmentIdentity, BTreeSet<String>>,
    sequence: usize,
}

impl SegmentProgressAccumulator {
    fn push_row(&mut self, row: SegmentProgressRow<'_>) {
        if row.mode.as_deref() != Some("segment") {
            return;
        }
        let Some(segment) = row.segment.filter(|value| !value.is_empty()) else {
            return;
        };
        let key = SegmentIdentity {
            stream: row.stream.map(Cow::into_owned),
            segment: segment.into_owned(),
        };
        match row.event.as_ref() {
            "sense.complete" => {
                self.sense_completions
                    .entry(key.clone())
                    .or_default()
                    .push(row.ts);
                update_latest(
                    &mut self.latest_sense,
                    key,
                    row.ts,
                    row.density.map(Cow::into_owned),
                );
            }
            "sense.change_detect" => update_latest(
                &mut self.latest_change,
                key,
                row.ts,
                row.change_class.map(Cow::into_owned),
            ),
            "facet.routing_pending" | "facet.routing_resolved" => push_record(
                &mut self.records,
                &mut self.sequence,
                key,
                Some("facet_routing".to_owned()),
                row.ts,
                if row.event.as_ref() == "facet.routing_pending" {
                    ProgressKind::Dispatch
                } else {
                    ProgressKind::Complete
                },
                None,
            ),
            "talent.dispatch" => push_record(
                &mut self.records,
                &mut self.sequence,
                key,
                row.name.map(Cow::into_owned),
                row.ts,
                ProgressKind::Dispatch,
                row.use_id.map(Cow::into_owned),
            ),
            "talent.complete" => push_record(
                &mut self.records,
                &mut self.sequence,
                key,
                row.name.map(Cow::into_owned),
                row.ts,
                ProgressKind::Complete,
                row.use_id.map(Cow::into_owned),
            ),
            "talent.fail" => push_record(
                &mut self.records,
                &mut self.sequence,
                key,
                row.name.map(Cow::into_owned),
                row.ts,
                ProgressKind::Fail,
                row.use_id.map(Cow::into_owned),
            ),
            "talent.skip" if row.reason.as_deref() == Some("capped") => push_record(
                &mut self.records,
                &mut self.sequence,
                key,
                row.name.map(Cow::into_owned),
                row.ts,
                ProgressKind::Capped,
                row.use_id.map(Cow::into_owned),
            ),
            "talent.skip"
                if matches!(row.reason.as_deref(), Some("no_config" | "not_applicable")) =>
            {
                if let Some(name) = row.name {
                    self.unconfigured
                        .entry(key)
                        .or_default()
                        .insert(name.into_owned());
                }
            }
            "talent.skip"
                if row.reason.as_deref() == Some("not_recommended")
                    && matches!(row.name.as_deref(), Some("screen" | "speaker_attribution")) =>
            {
                push_record(
                    &mut self.records,
                    &mut self.sequence,
                    key,
                    row.name.map(Cow::into_owned),
                    row.ts,
                    ProgressKind::NotRecommended,
                    None,
                );
            }
            _ => {}
        }
    }

    fn finish(mut self) -> BTreeMap<SegmentIdentity, SegmentProgress> {
        let keys = self
            .latest_sense
            .keys()
            .chain(self.latest_change.keys())
            .chain(self.records.keys())
            .chain(self.unconfigured.keys())
            .cloned()
            .collect::<BTreeSet<_>>();
        keys.into_iter()
            .map(|key| {
                let mut dispatched = BTreeSet::new();
                let mut completed = BTreeSet::new();
                let mut completed_uses = BTreeMap::new();
                let mut capped_by_skip = BTreeSet::new();
                // `None`: no Sense use was dispatched. `Some(None)`: the latest
                // one has not completed. `Some(Some(ts))`: it completed.
                let mut sense_dispatch: Option<Option<i64>> = None;
                if let Some(mut by_name) = self.records.remove(&key) {
                    for entries in by_name.values_mut() {
                        entries.sort_by_key(|item| (item.ts, item.sequence));
                    }
                    // Each pass starts with Sense and dispatches what it selects
                    // from the talents that exist now. A talent dispatched before
                    // the latest Sense belongs to an earlier pass, so the latest
                    // pass's selection supersedes it; otherwise a talent that was
                    // since removed would keep the segment unthought forever.
                    let pass_start = by_name.get("sense").and_then(|entries| {
                        entries
                            .iter()
                            .rfind(|item| item.kind == ProgressKind::Dispatch)
                            .map(|item| (item.ts, item.sequence))
                    });
                    for (name, entries) in by_name {
                        if name == "sense" {
                            sense_dispatch = entries
                                .iter()
                                .rfind(|item| item.kind == ProgressKind::Dispatch)
                                .map(|item| name_is_completed(&entries).then_some(item.ts));
                        }
                        // A fresh selection can withdraw optional work. A later
                        // dispatch restores the obligation; late worker outcomes
                        // cannot restore work that is no longer recommended.
                        if entries
                            .iter()
                            .rfind(|item| {
                                matches!(
                                    item.kind,
                                    ProgressKind::Dispatch | ProgressKind::NotRecommended
                                )
                            })
                            .is_some_and(|item| {
                                item.kind == ProgressKind::Dispatch
                                    && (name == "facet_routing"
                                        || pass_start
                                            .is_none_or(|start| (item.ts, item.sequence) >= start))
                            })
                        {
                            dispatched.insert(name.clone());
                        }
                        if qualifying_terminal(&entries)
                            .is_some_and(|item| item.kind == ProgressKind::Capped)
                        {
                            capped_by_skip.insert(name.clone());
                        }
                        if name_is_completed(&entries) {
                            if let Some(id) =
                                qualifying_terminal(&entries).and_then(|item| item.use_id.clone())
                            {
                                completed_uses.insert(name.clone(), id);
                            }
                            completed.insert(name);
                        }
                    }
                }
                let sensed_at = self.latest_sense.get(&key).map(|(ts, _)| *ts);
                // A model pass records one Sense completion after its dispatch. A
                // later one is a pass without a model call, which reads its input
                // when it records.
                let passes_since = |dispatched: i64| {
                    self.sense_completions
                        .get(&key)
                        .map_or(0, |all| all.iter().filter(|ts| **ts >= dispatched).count())
                };
                let sense_input_ms = match sense_dispatch {
                    None => sensed_at,
                    Some(None) => None,
                    Some(Some(dispatched)) if passes_since(dispatched) > 1 => sensed_at,
                    Some(Some(dispatched)) => sensed_at.map(|sensed| sensed.min(dispatched)),
                };
                let progress = SegmentProgress {
                    completed_uses,
                    sense_input_ms,
                    sensed: self.latest_sense.contains_key(&key),
                    density: self
                        .latest_sense
                        .get(&key)
                        .and_then(|(_, density)| density.clone()),
                    change_class: self
                        .latest_change
                        .get(&key)
                        .and_then(|(_, change)| change.clone()),
                    dispatched,
                    completed,
                    unconfigured: self.unconfigured.remove(&key).unwrap_or_default(),
                    capped_by_skip,
                };
                (key, progress)
            })
            .collect()
    }
}

struct FieldKey<'de>(Cow<'de, str>);

impl<'de> Deserialize<'de> for FieldKey<'de> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct FieldKeyVisitor;

        impl<'de> Visitor<'de> for FieldKeyVisitor {
            type Value = FieldKey<'de>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a JSON object key")
            }

            fn visit_borrowed_str<E: de::Error>(self, value: &'de str) -> Result<Self::Value, E> {
                Ok(FieldKey(Cow::Borrowed(value)))
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
                Ok(FieldKey(Cow::Owned(value.to_owned())))
            }

            fn visit_string<E: de::Error>(self, value: String) -> Result<Self::Value, E> {
                Ok(FieldKey(Cow::Owned(value)))
            }
        }

        deserializer.deserialize_str(FieldKeyVisitor)
    }
}

struct MaybeCowStr<'de>(Option<Cow<'de, str>>);

impl<'de> Deserialize<'de> for MaybeCowStr<'de> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct MaybeCowStrVisitor;

        impl<'de> Visitor<'de> for MaybeCowStrVisitor {
            type Value = MaybeCowStr<'de>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_borrowed_str<E: de::Error>(self, value: &'de str) -> Result<Self::Value, E> {
                Ok(MaybeCowStr(Some(Cow::Borrowed(value))))
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
                Ok(MaybeCowStr(Some(Cow::Owned(value.to_owned()))))
            }

            fn visit_string<E: de::Error>(self, value: String) -> Result<Self::Value, E> {
                Ok(MaybeCowStr(Some(Cow::Owned(value))))
            }

            fn visit_bool<E: de::Error>(self, _: bool) -> Result<Self::Value, E> {
                Ok(MaybeCowStr(None))
            }

            fn visit_i64<E: de::Error>(self, _: i64) -> Result<Self::Value, E> {
                Ok(MaybeCowStr(None))
            }

            fn visit_u64<E: de::Error>(self, _: u64) -> Result<Self::Value, E> {
                Ok(MaybeCowStr(None))
            }

            fn visit_f64<E: de::Error>(self, _: f64) -> Result<Self::Value, E> {
                Ok(MaybeCowStr(None))
            }

            fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(MaybeCowStr(None))
            }

            fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(MaybeCowStr(None))
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                while seq.next_element::<de::IgnoredAny>()?.is_some() {}
                Ok(MaybeCowStr(None))
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                while map
                    .next_entry::<de::IgnoredAny, de::IgnoredAny>()?
                    .is_some()
                {}
                Ok(MaybeCowStr(None))
            }
        }

        deserializer.deserialize_any(MaybeCowStrVisitor)
    }
}

struct MaybeI64(Option<i64>);

impl<'de> Deserialize<'de> for MaybeI64 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct MaybeI64Visitor;

        impl<'de> Visitor<'de> for MaybeI64Visitor {
            type Value = MaybeI64;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_i64<E: de::Error>(self, value: i64) -> Result<Self::Value, E> {
                Ok(MaybeI64(Some(value)))
            }

            fn visit_u64<E: de::Error>(self, value: u64) -> Result<Self::Value, E> {
                Ok(MaybeI64(i64::try_from(value).ok()))
            }

            fn visit_f64<E: de::Error>(self, _: f64) -> Result<Self::Value, E> {
                Ok(MaybeI64(None))
            }

            fn visit_bool<E: de::Error>(self, _: bool) -> Result<Self::Value, E> {
                Ok(MaybeI64(None))
            }

            fn visit_borrowed_str<E: de::Error>(self, _: &'de str) -> Result<Self::Value, E> {
                Ok(MaybeI64(None))
            }

            fn visit_str<E: de::Error>(self, _: &str) -> Result<Self::Value, E> {
                Ok(MaybeI64(None))
            }

            fn visit_string<E: de::Error>(self, _: String) -> Result<Self::Value, E> {
                Ok(MaybeI64(None))
            }

            fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(MaybeI64(None))
            }

            fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(MaybeI64(None))
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                while seq.next_element::<de::IgnoredAny>()?.is_some() {}
                Ok(MaybeI64(None))
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                while map
                    .next_entry::<de::IgnoredAny, de::IgnoredAny>()?
                    .is_some()
                {}
                Ok(MaybeI64(None))
            }
        }

        deserializer.deserialize_any(MaybeI64Visitor)
    }
}

struct SegmentProgressRow<'de> {
    ts: i64,
    event: Cow<'de, str>,
    mode: Option<Cow<'de, str>>,
    segment: Option<Cow<'de, str>>,
    stream: Option<Cow<'de, str>>,
    name: Option<Cow<'de, str>>,
    use_id: Option<Cow<'de, str>>,
    reason: Option<Cow<'de, str>>,
    density: Option<Cow<'de, str>>,
    change_class: Option<Cow<'de, str>>,
}

impl<'de> Deserialize<'de> for SegmentProgressRow<'de> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct SegmentProgressRowVisitor;

        impl<'de> Visitor<'de> for SegmentProgressRowVisitor {
            type Value = SegmentProgressRow<'de>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a health log record object")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut ts: Option<i64> = None;
                let mut event: Option<Cow<'de, str>> = None;
                let mut mode: Option<Cow<'de, str>> = None;
                let mut segment: Option<Cow<'de, str>> = None;
                let mut stream: Option<Cow<'de, str>> = None;
                let mut name: Option<Cow<'de, str>> = None;
                let mut use_id: Option<Cow<'de, str>> = None;
                let mut reason: Option<Cow<'de, str>> = None;
                let mut density: Option<Cow<'de, str>> = None;
                let mut change_class: Option<Cow<'de, str>> = None;

                // Drain the whole object before checking required fields so
                // torn tails still fail with EOF and duplicate keys overwrite
                // in both directions, matching `RunLogRecord` deserialization.
                while let Some(key) = map.next_key::<FieldKey<'de>>()? {
                    match key.0.as_ref() {
                        "ts" => ts = map.next_value::<MaybeI64>()?.0,
                        "event" => event = map.next_value::<MaybeCowStr<'de>>()?.0,
                        "mode" => mode = map.next_value::<MaybeCowStr<'de>>()?.0,
                        "segment" => segment = map.next_value::<MaybeCowStr<'de>>()?.0,
                        "stream" => stream = map.next_value::<MaybeCowStr<'de>>()?.0,
                        "name" => name = map.next_value::<MaybeCowStr<'de>>()?.0,
                        "use_id" => use_id = map.next_value::<MaybeCowStr<'de>>()?.0,
                        "reason" => reason = map.next_value::<MaybeCowStr<'de>>()?.0,
                        "density" => density = map.next_value::<MaybeCowStr<'de>>()?.0,
                        "change_class" => change_class = map.next_value::<MaybeCowStr<'de>>()?.0,
                        _ => {
                            let _: de::IgnoredAny = map.next_value()?;
                        }
                    }
                }

                let event = event.ok_or_else(|| de::Error::custom("event must be a string"))?;
                let ts = ts.ok_or_else(|| de::Error::custom("ts must be an i64 JSON integer"))?;
                Ok(SegmentProgressRow {
                    ts,
                    event,
                    mode,
                    segment,
                    stream,
                    name,
                    use_id,
                    reason,
                    density,
                    change_class,
                })
            }
        }

        deserializer.deserialize_map(SegmentProgressRowVisitor)
    }
}

pub(crate) fn fold_segment_progress(
    scanned: &[RunLogRecord],
) -> BTreeMap<SegmentIdentity, SegmentProgress> {
    let mut accumulator = SegmentProgressAccumulator::default();
    for record in scanned {
        let Some(payload) = record.event.payload() else {
            continue;
        };
        accumulator.push_row(SegmentProgressRow {
            ts: record.ts,
            event: Cow::Borrowed(record.event.kind()),
            mode: payload.mode.as_deref().map(Cow::Borrowed),
            segment: payload.segment.as_deref().map(Cow::Borrowed),
            stream: payload.stream.as_deref().map(Cow::Borrowed),
            name: payload.name.as_deref().map(Cow::Borrowed),
            use_id: payload.use_id.as_deref().map(Cow::Borrowed),
            reason: payload.reason.as_deref().map(Cow::Borrowed),
            density: payload.density.as_deref().map(Cow::Borrowed),
            change_class: payload.change_class.as_deref().map(Cow::Borrowed),
        });
    }
    accumulator.finish()
}

fn push_record(
    records: &mut BTreeMap<SegmentIdentity, BTreeMap<String, Vec<ProgressRecord>>>,
    sequence: &mut usize,
    key: SegmentIdentity,
    name: Option<String>,
    ts: i64,
    kind: ProgressKind,
    use_id: Option<String>,
) {
    let Some(name) = name else { return };
    *sequence += 1;
    records
        .entry(key)
        .or_default()
        .entry(name)
        .or_default()
        .push(ProgressRecord {
            ts,
            sequence: *sequence,
            kind,
            use_id,
        });
}

fn update_latest(
    values: &mut BTreeMap<SegmentIdentity, (i64, Option<String>)>,
    key: SegmentIdentity,
    ts: i64,
    value: Option<String>,
) {
    if values.get(&key).is_none_or(|(latest, _)| ts >= *latest) {
        values.insert(key, (ts, value));
    }
}

fn latest_terminal(entries: &[ProgressRecord]) -> Option<&ProgressRecord> {
    entries
        .iter()
        .rfind(|item| item.kind != ProgressKind::Dispatch)
}

fn qualifying_terminal(entries: &[ProgressRecord]) -> Option<&ProgressRecord> {
    let last_dispatch = entries
        .iter()
        .rfind(|item| item.kind == ProgressKind::Dispatch);
    let Some(dispatch) = last_dispatch else {
        return latest_terminal(entries);
    };
    // Legacy dispatch/terminal rows on disk predate use_id correlation and
    // cannot be rewritten, so a missing use_id on either side falls back to
    // record order.
    entries.iter().rfind(|item| {
        item.kind != ProgressKind::Dispatch
            && (item.ts, item.sequence) > (dispatch.ts, dispatch.sequence)
            && use_id_matches(&dispatch.use_id, &item.use_id)
    })
}

fn name_is_completed(entries: &[ProgressRecord]) -> bool {
    qualifying_terminal(entries).is_some_and(|item| item.kind == ProgressKind::Complete)
}

fn use_id_matches(dispatch: &Option<String>, terminal: &Option<String>) -> bool {
    match (dispatch, terminal) {
        (Some(left), Some(right)) => left == right,
        _ => true,
    }
}

/// Pending routing revisions from the same durable run log used by segment repair.
pub fn read_pending_facet_routing<S: HealthLogSource>(
    source: &S,
    day: &str,
) -> Result<FoldRead<BTreeMap<SegmentIdentity, Option<String>>>, HealthError> {
    let scanned = read_day_records(source, day)?;
    Ok(FoldRead {
        value: fold_pending_facet_routing(&scanned.value),
        malformed_line_count: scanned.malformed_line_count,
    })
}

pub(crate) fn fold_pending_facet_routing(
    ordered_records: &[RunLogRecord],
) -> BTreeMap<SegmentIdentity, Option<String>> {
    let mut pending = BTreeMap::new();
    for record in ordered_records {
        let (payload, unresolved) = match &record.event {
            HealthEvent::FacetRoutingPending(payload) => (payload, true),
            HealthEvent::FacetRoutingResolved(payload) => (payload, false),
            _ => continue,
        };
        let Some(segment) = &payload.segment else {
            continue;
        };
        let key = SegmentIdentity {
            stream: payload.stream.clone(),
            segment: segment.clone(),
        };
        if unresolved {
            pending.insert(
                key,
                payload
                    .extensions
                    .get("input_fingerprint")
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_owned),
            );
        } else {
            pending.remove(&key);
        }
    }
    pending
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::Write;
    use std::path::PathBuf;

    use solstone_core_journal_io::{
        JournalRoot,
        operational_log::{OplogFormat, create_oplog_at},
    };

    use super::{fold_segment_progress, read_segment_progress, read_segment_progress_for_backlog};
    use crate::read::read_day_records;
    use crate::{FilesystemHealthLogSource, HealthError, HealthLogSource};

    struct UnsortedSource(Vec<PathBuf>);

    impl HealthLogSource for UnsortedSource {
        fn health_log_paths(&self, _day: &str) -> Result<Vec<PathBuf>, HealthError> {
            Ok(self.0.clone())
        }
    }

    fn assert_matches_reference<S: HealthLogSource>(source: &S, day: &str, context: &str) {
        let scanned = read_day_records(source, day).unwrap();
        let expected_value = fold_segment_progress(&scanned.value);
        let expected_malformed = scanned.malformed_line_count;

        let actual = read_segment_progress(source, day).unwrap();
        assert_eq!(actual.value, expected_value, "value mismatch: {context}");
        assert_eq!(
            actual.malformed_line_count, expected_malformed,
            "malformed count mismatch: {context}"
        );

        let backlog = read_segment_progress_for_backlog(source, day).unwrap();
        assert_eq!(backlog, expected_value, "backlog mismatch: {context}");
    }

    #[test]
    fn streaming_progress_matches_reference_on_duplicates_numbers_escapes_and_order() {
        let root = tempfile::tempdir().unwrap();
        let day = "20260410";
        let health = root.path().join("chronicle").join(day).join("health");
        fs::create_dir_all(&health).unwrap();

        // Two files with out-of-order timestamps and equal-timestamp tie-breaking
        // between sense dispatch and talent dispatch, plus edge-case JSON lines.
        let file_a = health.join("01-first.jsonl");
        let file_b = health.join("02-second.jsonl");
        fs::write(
            &file_a,
            concat!(
                // Duplicate keys: invalid -> valid populates event & ts.
                r#"{"event":123,"event":"sense.complete","ts":1.5,"ts":200,"mode":"segment","stream":"phone","segment":"090000_60","density":"active"}"#,
                "\n",
                // Duplicate keys: valid -> invalid clears density back to None (later ts=210).
                r#"{"event":"sense.complete","ts":210,"mode":"segment","stream":"phone","segment":"090000_60","density":"active","density":99}"#,
                "\n",
                // Duplicate keys: valid -> invalid clears event/ts -> malformed!
                r#"{"event":"sense.complete","event":null,"ts":220,"mode":"segment","segment":"bad_ev"}"#,
                "\n",
                r#"{"event":"sense.complete","ts":220,"ts":"nope","mode":"segment","segment":"bad_ts"}"#,
                "\n",
                // Integral float and i64::MAX + 1 overflow -> malformed!
                r#"{"event":"sense.complete","ts":1.0,"mode":"segment","segment":"float_ts"}"#,
                "\n",
                r#"{"event":"sense.complete","ts":9223372036854775808,"mode":"segment","segment":"overflow_ts"}"#,
                "\n",
                // Trailing garbage after `}` -> malformed!
                r#"{"event":"sense.complete","ts":230,"mode":"segment","segment":"trailing"} garbage"#,
                "\n",
                // Non-object line -> malformed!
                "[\"not\",\"object\"]\n",
                // Unicode-escaped key + value for mode="segment".
                "{\"event\":\"sense.complete\",\"ts\":250,\"\\u006dode\":\"s\\u0065gment\",\"stream\":\"phone\",\"segment\":\"100000_60\",\"density\":\"idle\"}\n",
                // Equal-ts talent dispatch BEFORE sense dispatch across files.
                r#"{"event":"talent.dispatch","ts":500,"mode":"segment","stream":"phone","segment":"110000_60","name":"documents","use_id":"u1"}"#,
                "\n",
            ),
        )
        .unwrap();

        fs::write(
            &file_b,
            concat!(
                // Out-of-order earlier ts=100 in second file.
                r#"{"event":"talent.dispatch","ts":100,"mode":"segment","stream":"phone","segment":"110000_60","name":"sense","use_id":"s0"}"#,
                "\n",
                // Equal ts=500 sense dispatch AFTER documents dispatch in 01-first.jsonl.
                r#"{"event":"talent.dispatch","ts":500,"mode":"segment","stream":"phone","segment":"110000_60","name":"sense","use_id":"s1"}"#,
                "\n",
                r#"{"event":"sense.complete","ts":510,"mode":"segment","stream":"phone","segment":"110000_60","density":"active"}"#,
                "\n",
                r#"{"event":"talent.complete","ts":510,"mode":"segment","stream":"phone","segment":"110000_60","name":"sense","use_id":"s1"}"#,
                "\n",
                // Non-segment row with nested arrays/maps.
                r#"{"event":"run.start","ts":520,"mode":"daily","extra":[1,2,{"a":true}]}"#,
                "\n",
            ),
        )
        .unwrap();

        let fs_source = FilesystemHealthLogSource::new(root.path());
        assert_matches_reference(&fs_source, day, "filesystem source");

        // Unsorted custom HealthLogSource must still produce identical results.
        let unsorted = UnsortedSource(vec![file_b, file_a]);
        assert_matches_reference(&unsorted, day, "unsorted custom source");
    }

    #[test]
    fn streaming_progress_matches_reference_on_torn_oplog_tails() {
        let root = tempfile::tempdir().unwrap();
        let day = "20260411";
        let source = FilesystemHealthLogSource::new(root.path());
        let opened = jiff::civil::date(2026, 4, 11)
            .at(12, 0, 0, 0)
            .to_zoned_datetime(jiff::tz::TimeZone::UTC)
            .unwrap();
        let mut log = create_oplog_at(
            JournalRoot::open(root.path()).unwrap(),
            "think",
            "segment",
            OplogFormat::Jsonl,
            &opened,
        )
        .unwrap();
        let path = root
            .path()
            .join("chronicle")
            .join(day)
            .join("health")
            .join(log.leaf_name());
        log.write_all(
            br#"{"event":"sense.complete","ts":10,"mode":"segment","stream":"phone","segment":"080000_60","density":"active"}"#,
        )
        .unwrap();
        log.write_all(b"\n").unwrap();
        drop(log);
        let prefix = fs::read(&path).unwrap();

        for (label, tail) in [
            (
                "torn after invalid event int",
                br#"{"event":123,"ts":"#.as_slice(),
            ),
            (
                "torn after float ts",
                br#"{"ts":1.5,"event":"run"#.as_slice(),
            ),
            (
                "torn inside nested value after bad event",
                br#"{"event":null,"extra":[1,{"k":"#.as_slice(),
            ),
            (
                "complete missing event",
                br#"{"ts":20,"mode":"segment","segment":"080000_60"}"#.as_slice(),
            ),
            (
                "zero-padded torn tail",
                b"{\"event\":\"sense.complete\",\"ts\":20,\"mode\":\"seg\0\0".as_slice(),
            ),
        ] {
            let bytes = [&prefix[..], tail].concat();
            fs::write(&path, &bytes).unwrap();
            assert_matches_reference(&source, day, label);
        }
    }
}
