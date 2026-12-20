// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::{BTreeMap, BTreeSet};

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
    let scanned = read_day_records(source, day)?;
    Ok(FoldRead {
        value: fold_segment_progress(&scanned.value),
        malformed_line_count: scanned.malformed_line_count,
    })
}

pub(crate) fn fold_segment_progress(
    scanned: &[RunLogRecord],
) -> BTreeMap<SegmentIdentity, SegmentProgress> {
    let mut latest_sense: BTreeMap<SegmentIdentity, (i64, Option<String>)> = BTreeMap::new();
    let mut sense_completions: BTreeMap<SegmentIdentity, Vec<i64>> = BTreeMap::new();
    let mut latest_change: BTreeMap<SegmentIdentity, (i64, Option<String>)> = BTreeMap::new();
    let mut records: BTreeMap<SegmentIdentity, BTreeMap<String, Vec<ProgressRecord>>> =
        BTreeMap::new();
    let mut unconfigured: BTreeMap<SegmentIdentity, BTreeSet<String>> = BTreeMap::new();
    let mut sequence = 0;
    for record in scanned {
        let Some(payload) = record.event.payload() else {
            continue;
        };
        if payload.mode.as_deref() != Some("segment") {
            continue;
        }
        let Some(segment) = payload.segment.clone().filter(|value| !value.is_empty()) else {
            continue;
        };
        let key = SegmentIdentity {
            stream: payload.stream.clone(),
            segment,
        };
        match &record.event {
            HealthEvent::SenseComplete(_) => {
                sense_completions
                    .entry(key.clone())
                    .or_default()
                    .push(record.ts);
                update_latest(&mut latest_sense, key, record.ts, payload.density.clone())
            }
            HealthEvent::SenseChangeDetect(_) => update_latest(
                &mut latest_change,
                key,
                record.ts,
                payload.change_class.clone(),
            ),
            HealthEvent::FacetRoutingPending(_) | HealthEvent::FacetRoutingResolved(_) => {
                push_record(
                    &mut records,
                    &mut sequence,
                    key,
                    Some("facet_routing".to_owned()),
                    record.ts,
                    if matches!(record.event, HealthEvent::FacetRoutingPending(_)) {
                        ProgressKind::Dispatch
                    } else {
                        ProgressKind::Complete
                    },
                    None,
                )
            }
            HealthEvent::TalentDispatch(_) => push_record(
                &mut records,
                &mut sequence,
                key,
                payload.name.clone(),
                record.ts,
                ProgressKind::Dispatch,
                payload.use_id.clone(),
            ),
            HealthEvent::TalentComplete(_) => push_record(
                &mut records,
                &mut sequence,
                key,
                payload.name.clone(),
                record.ts,
                ProgressKind::Complete,
                payload.use_id.clone(),
            ),
            HealthEvent::TalentFail(_) => push_record(
                &mut records,
                &mut sequence,
                key,
                payload.name.clone(),
                record.ts,
                ProgressKind::Fail,
                payload.use_id.clone(),
            ),
            HealthEvent::TalentSkip(_) if payload.reason.as_deref() == Some("capped") => {
                push_record(
                    &mut records,
                    &mut sequence,
                    key,
                    payload.name.clone(),
                    record.ts,
                    ProgressKind::Capped,
                    payload.use_id.clone(),
                )
            }
            HealthEvent::TalentSkip(_)
                if matches!(
                    payload.reason.as_deref(),
                    Some("no_config" | "not_applicable")
                ) =>
            {
                if let Some(name) = payload.name.clone() {
                    unconfigured.entry(key).or_default().insert(name);
                }
            }
            HealthEvent::TalentSkip(_)
                if payload.reason.as_deref() == Some("not_recommended")
                    && matches!(
                        payload.name.as_deref(),
                        Some("screen" | "speaker_attribution")
                    ) =>
            {
                push_record(
                    &mut records,
                    &mut sequence,
                    key,
                    payload.name.clone(),
                    record.ts,
                    ProgressKind::NotRecommended,
                    None,
                )
            }
            _ => {}
        }
    }
    let keys = latest_sense
        .keys()
        .chain(latest_change.keys())
        .chain(records.keys())
        .chain(unconfigured.keys())
        .cloned()
        .collect::<BTreeSet<_>>();
    keys.into_iter()
        .map(|key| {
            let mut dispatched = BTreeSet::new();
            let mut completed = BTreeSet::new();
            let mut completed_uses = BTreeMap::new();
            let mut capped_by_skip = BTreeSet::new();
            // `None`: no Sense use was dispatched.  `Some(None)`: the latest
            // one has not completed.  `Some(Some(ts))`: it completed.
            let mut sense_dispatch: Option<Option<i64>> = None;
            if let Some(mut by_name) = records.remove(&key) {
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
            let sensed_at = latest_sense.get(&key).map(|(ts, _)| *ts);
            // A model pass records one Sense completion after its dispatch. A
            // later one is a pass without a model call, which reads its input
            // when it records.
            let passes_since = |dispatched: i64| {
                sense_completions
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
                sensed: latest_sense.contains_key(&key),
                density: latest_sense
                    .get(&key)
                    .and_then(|(_, density)| density.clone()),
                change_class: latest_change
                    .get(&key)
                    .and_then(|(_, change)| change.clone()),
                dispatched,
                completed,
                unconfigured: unconfigured.remove(&key).unwrap_or_default(),
                capped_by_skip,
            };
            (key, progress)
        })
        .collect()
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
