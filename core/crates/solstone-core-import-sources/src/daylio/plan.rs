// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use sha2::{Digest, Sha256};
use solstone_core_format::markdown::literal_markup;
use solstone_core_format::obsidian::{NoteEntry, render_edit_document, render_transcript_document};
use solstone_core_format::stored_markdown::{Document, imported::Copy};
use solstone_core_import::size::{ImportSize, Recording};
use solstone_core_time::{LocalResult, from_local};

use super::{
    Choice, ChoiceError, Diary, DiaryRow, FileError, FoldSide, Ledger, Limit, MAX_PLAN_BYTES,
    Occurrence, Plan, PlanRequest, PlannedFile, REVIEW_PAGE_LEN, ReviewKind, ReviewPage, ReviewRow,
    ReviewSample, STREAM, StoredOccurrence,
};
use crate::daylio::read::truncate_sample;
use crate::shared::window_by_offset;

fn push_lp(buf: &mut Vec<u8>, bytes: &[u8]) {
    let len = bytes.len() as u32;
    buf.extend_from_slice(&len.to_be_bytes());
    buf.extend_from_slice(bytes);
}

fn is_outside_range(
    civil_date: &str,
    range: Option<(jiff::civil::Date, jiff::civil::Date)>,
) -> bool {
    let Some((start_date, end_date)) = range else {
        return false;
    };
    let parts: Vec<&str> = civil_date.split('-').collect();
    if parts.len() != 3 {
        return false;
    }
    let (Ok(y), Ok(m), Ok(d)) = (
        parts[0].parse::<i32>(),
        parts[1].parse::<u32>(),
        parts[2].parse::<u32>(),
    ) else {
        return false;
    };
    let Ok(row_date) = jiff::civil::Date::new(y as i16, m as i8, d as i8) else {
        return false;
    };
    row_date < start_date || row_date > end_date
}

pub(crate) fn canonical_fingerprint(row: &DiaryRow) -> String {
    let mut preimage = Vec::new();
    preimage.extend_from_slice(b"daylio.identity.v1\0");
    push_lp(&mut preimage, row.civil_date.as_bytes());
    push_lp(&mut preimage, row.civil_time.as_bytes());
    push_lp(&mut preimage, row.mood.as_bytes());
    push_lp(&mut preimage, row.activities.as_bytes());
    push_lp(&mut preimage, row.title.as_bytes());
    push_lp(&mut preimage, row.body.as_bytes());
    for (name, val) in &row.extras {
        push_lp(&mut preimage, name.as_bytes());
        push_lp(&mut preimage, val.as_bytes());
    }
    let hash = Sha256::digest(&preimage);
    format!("{hash:x}")
}

#[derive(Clone, Debug)]
enum RowDisposition<'a> {
    OutsideRange,
    Omitted,
    Gap,
    UnplacedFold,
    Conflict {
        candidates: Vec<String>,
    },
    Matched {
        stored: &'a Occurrence,
    },
    Replace {
        stored: &'a Occurrence,
    },
    Edit {
        target: String,
        stored: &'a Occurrence,
    },
    KeepExisting {
        target: String,
    },
    New,
}

#[derive(Clone, Debug)]
struct ResolvedRow<'a> {
    row: &'a DiaryRow,
    fingerprint: String,
    ordinal: usize,
    disposition: RowDisposition<'a>,
    instant: Option<jiff::Timestamp>,
    fold_side: Option<FoldSide>,
}

#[derive(Clone, Debug)]
enum PlacementItemTag {
    Anchor {
        journal_day: String,
        segment_key: String,
        start: jiff::Timestamp,
    },
    NewItem {
        resolved_idx: usize,
    },
}

pub fn plan(diary: &Diary, request: &PlanRequest<'_>) -> Result<Plan, FileError> {
    let mut blockers = Vec::new();

    // Group incoming rows by canonical fingerprint to compute multiset ordinals
    let mut fingerprint_counts: HashMap<String, usize> = HashMap::new();
    let mut row_fingerprints = Vec::with_capacity(diary.rows.len());
    for row in &diary.rows {
        let fp = canonical_fingerprint(row);
        let count = fingerprint_counts.entry(fp.clone()).or_insert(0);
        let ord = *count;
        *count += 1;
        row_fingerprints.push((fp, ord));
    }

    // Group stored occurrences by fingerprint
    let mut stored_by_fp: HashMap<&str, Vec<&Occurrence>> = HashMap::new();
    for occ in &request.ledger.occurrences {
        stored_by_fp
            .entry(occ.fingerprint.as_str())
            .or_default()
            .push(occ);
    }
    for occurrences in stored_by_fp.values_mut() {
        occurrences.sort_by(|a, b| a.id.cmp(&b.id));
    }

    // Index stored occurrences by civil date + minute
    let mut stored_by_minute: HashMap<(&str, &str), Vec<&Occurrence>> = HashMap::new();
    for occ in &request.ledger.occurrences {
        stored_by_minute
            .entry((&occ.source_civil_date, &occ.source_civil_minute))
            .or_default()
            .push(occ);
    }

    for occurrences in stored_by_minute.values_mut() {
        occurrences.sort_by(|a, b| a.id.cmp(&b.id));
    }

    let is_selected = |rec: u64| -> bool {
        match &request.records {
            Some(set) => set.contains(&rec),
            None => true,
        }
    };

    // Check failures from reader
    for failure in &diary.failures {
        let rec = match failure {
            super::RowFailure::FieldCount { record, .. } => *record,
            super::RowFailure::LocalDate { record, .. } => *record,
            super::RowFailure::LocalTime { record } => *record,
            super::RowFailure::Gap { record } => *record,
        };
        if is_selected(rec) && !request.omit.contains(&rec) {
            blockers.push(format!("{failure}"));
        }
    }

    // Pass 1: exact matches
    let mut paired_stored_ids: HashSet<&str> = HashSet::new();
    let mut exact_matches: HashMap<usize, &Occurrence> = HashMap::new();

    for (idx, _row) in diary.rows.iter().enumerate() {
        let (fp, ord) = &row_fingerprints[idx];
        if let Some(stored) = stored_by_fp
            .get(fp.as_str())
            .and_then(|list| list.get(*ord))
        {
            exact_matches.insert(idx, stored);
            paired_stored_ids.insert(stored.id.as_str());
        }
    }

    // Pass 2: resolve disposition, choices, dates, time
    let mut consumed_targets: HashSet<&str> = HashSet::new();
    let mut resolved_rows: Vec<ResolvedRow<'_>> = Vec::with_capacity(diary.rows.len());

    for (idx, row) in diary.rows.iter().enumerate() {
        let (fp, ord) = (&row_fingerprints[idx].0, row_fingerprints[idx].1);

        if request.omit.contains(&row.record) {
            resolved_rows.push(ResolvedRow {
                row,
                fingerprint: fp.clone(),
                ordinal: ord,
                disposition: RowDisposition::Omitted,
                instant: None,
                fold_side: None,
            });
            continue;
        }

        let is_row_selected = is_selected(row.record);

        // Date range check
        if is_outside_range(&row.civil_date, request.date_range) {
            resolved_rows.push(ResolvedRow {
                row,
                fingerprint: fp.clone(),
                ordinal: ord,
                disposition: RowDisposition::OutsideRange,
                instant: None,
                fold_side: None,
            });
            continue;
        }

        // Time resolution via from_local
        let dt_parts: Vec<&str> = row.civil_date.split('-').collect();
        let tm_parts: Vec<&str> = row.civil_time.split(':').collect();
        let (resolved_instant, resolved_fold, is_gap, is_unplaced_fold) = if dt_parts.len() == 3
            && tm_parts.len() == 2
        {
            let y: i32 = dt_parts[0].parse().unwrap_or(2000);
            let m: u32 = dt_parts[1].parse().unwrap_or(1);
            let d: u32 = dt_parts[2].parse().unwrap_or(1);
            let hr: u32 = tm_parts[0].parse().unwrap_or(0);
            let min: u32 = tm_parts[1].parse().unwrap_or(0);

            let civil_dt =
                jiff::civil::date(y as i16, m as i8, d as i8).at(hr as i8, min as i8, 0, 0);
            match from_local(request.source_zone, civil_dt) {
                LocalResult::Single(z) => (Some(z.timestamp()), None, false, false),
                LocalResult::None => {
                    if is_row_selected {
                        blockers.push(format!("{}", super::RowFailure::Gap { record: row.record }));
                    }
                    (None, None, true, false)
                }
                LocalResult::Ambiguous(earlier, later) => {
                    let fold_key = format!("{}T{}", row.civil_date, row.civil_time);
                    match request.fold_choices.get(&fold_key) {
                        Some(FoldSide::Earlier) => (
                            Some(earlier.timestamp()),
                            Some(FoldSide::Earlier),
                            false,
                            false,
                        ),
                        Some(FoldSide::Later) => {
                            (Some(later.timestamp()), Some(FoldSide::Later), false, false)
                        }
                        None => {
                            if is_row_selected {
                                blockers.push(format!(
                                    "record {}: unresolved fold at {}",
                                    row.record, fold_key
                                ));
                            }
                            (None, None, false, true)
                        }
                    }
                }
            }
        } else {
            (None, None, false, false)
        };

        // Determine disposition
        let disposition = if is_gap {
            RowDisposition::Gap
        } else if is_unplaced_fold {
            RowDisposition::UnplacedFold
        } else if let Some(stored) = exact_matches.get(&idx) {
            let has_replace = request.choices.iter().any(|c| match c {
                Choice::Replace { occurrence } => occurrence == &stored.id,
                _ => false,
            });
            if has_replace {
                RowDisposition::Replace { stored }
            } else {
                RowDisposition::Matched { stored }
            }
        } else {
            // Find unpaired edit candidates sharing civil date + minute
            let candidates: Vec<&Occurrence> = stored_by_minute
                .get(&(&row.civil_date, &row.civil_time))
                .map(|list| {
                    list.iter()
                        .filter(|occ| !paired_stored_ids.contains(occ.id.as_str()))
                        .copied()
                        .collect()
                })
                .unwrap_or_default();

            if candidates.is_empty() {
                RowDisposition::New
            } else {
                let candidate_ids: Vec<String> =
                    candidates.iter().map(|occ| occ.id.clone()).collect();
                let user_choice = request.choices.iter().find(|c| match c {
                    Choice::KeepExisting { incoming, .. }
                    | Choice::AddDistinct { incoming }
                    | Choice::RecordEdit { incoming, .. } => *incoming == row.record,
                    Choice::Replace { .. } => false,
                });

                match user_choice {
                    Some(Choice::KeepExisting { target, .. }) => {
                        if !candidate_ids.contains(target) {
                            if is_row_selected {
                                blockers.push(format!(
                                    "record {}: choice target {target} is not an edit candidate",
                                    row.record
                                ));
                            }
                            RowDisposition::Conflict {
                                candidates: candidate_ids,
                            }
                        } else if consumed_targets.contains(target.as_str()) {
                            if is_row_selected {
                                blockers.push(format!(
                                    "{}",
                                    ChoiceError::TargetConsumed {
                                        target: target.clone()
                                    }
                                ));
                            }
                            RowDisposition::Conflict {
                                candidates: candidate_ids,
                            }
                        } else {
                            consumed_targets.insert(target.as_str());
                            RowDisposition::KeepExisting {
                                target: target.clone(),
                            }
                        }
                    }
                    Some(Choice::RecordEdit { target, .. }) => {
                        if !candidate_ids.contains(target) {
                            if is_row_selected {
                                blockers.push(format!(
                                    "record {}: choice target {target} is not an edit candidate",
                                    row.record
                                ));
                            }
                            RowDisposition::Conflict {
                                candidates: candidate_ids,
                            }
                        } else if consumed_targets.contains(target.as_str()) {
                            if is_row_selected {
                                blockers.push(format!(
                                    "{}",
                                    ChoiceError::TargetConsumed {
                                        target: target.clone()
                                    }
                                ));
                            }
                            RowDisposition::Conflict {
                                candidates: candidate_ids,
                            }
                        } else {
                            consumed_targets.insert(target.as_str());
                            let stored = candidates
                                .iter()
                                .find(|occ| occ.id == *target)
                                .copied()
                                .unwrap();
                            RowDisposition::Edit {
                                target: target.clone(),
                                stored,
                            }
                        }
                    }
                    Some(Choice::AddDistinct { .. }) => RowDisposition::New,
                    _ => {
                        if is_row_selected {
                            blockers.push(format!(
                                "record {}: conflict with candidates [{}]",
                                row.record,
                                candidate_ids.join(", ")
                            ));
                        }
                        RowDisposition::Conflict {
                            candidates: candidate_ids,
                        }
                    }
                }
            }
        };

        resolved_rows.push(ResolvedRow {
            row,
            fingerprint: fp.clone(),
            ordinal: ord,
            disposition,
            instant: resolved_instant,
            fold_side: resolved_fold,
        });
    }

    let is_blocked = !blockers.is_empty();

    // Plan placement and document recomposition
    let mut placement_items = Vec::new();
    for occ in &request.ledger.occurrences {
        let ts = jiff::Timestamp::from_second(occ.window_start_epoch)
            .unwrap_or(jiff::Timestamp::UNIX_EPOCH);
        placement_items.push((
            ts,
            String::new(),
            0,
            PlacementItemTag::Anchor {
                journal_day: occ.journal_day.clone(),
                segment_key: occ.segment_key.clone(),
                start: ts,
            },
        ));
    }

    let mut new_item_indices = Vec::new();
    if !is_blocked {
        for (idx, rrow) in resolved_rows.iter().enumerate() {
            if !is_selected(rrow.row.record) {
                continue;
            }
            match &rrow.disposition {
                RowDisposition::New
                | RowDisposition::Edit { .. }
                | RowDisposition::Replace { .. } => {
                    if let Some(ts) = rrow.instant {
                        placement_items.push((
                            ts,
                            rrow.fingerprint.clone(),
                            rrow.ordinal,
                            PlacementItemTag::NewItem { resolved_idx: idx },
                        ));
                        new_item_indices.push(idx);
                    }
                }
                _ => {}
            }
        }
    }

    // Sort placement items: (timestamp, fingerprint, ordinal) with anchors sorting first
    placement_items.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| a.1.cmp(&b.1))
            .then_with(|| a.2.cmp(&b.2))
    });

    let window_inputs: Vec<(jiff::Timestamp, PlacementItemTag)> = placement_items
        .into_iter()
        .map(|(ts, _, _, tag)| (ts, tag))
        .collect();

    let windows = window_by_offset(window_inputs, request.journal_zone);

    let mut assigned_placements: HashMap<usize, (String, String, i64)> = HashMap::new();
    for win in &windows {
        let anchors: Vec<&PlacementItemTag> = win
            .items
            .iter()
            .map(|(_, tag)| tag)
            .filter(|tag| matches!(tag, PlacementItemTag::Anchor { .. }))
            .collect();

        for (ts, tag) in &win.items {
            if let PlacementItemTag::NewItem { resolved_idx } = tag {
                let matching_anchor = anchors.iter().rev().find_map(|a| match a {
                    PlacementItemTag::Anchor {
                        journal_day,
                        segment_key,
                        start,
                    } if *journal_day == win.day
                        && *ts >= *start
                        && (*ts - *start).as_secs() < 300
                        && request.journal_zone.to_offset(*ts)
                            == request.journal_zone.to_offset(*start) =>
                    {
                        Some((journal_day.clone(), segment_key.clone(), start.as_second()))
                    }
                    _ => None,
                });

                let (day, seg, start_sec) = matching_anchor.unwrap_or_else(|| {
                    (
                        win.day.clone(),
                        win.segment_key.clone(),
                        win.start.as_second(),
                    )
                });

                assigned_placements.insert(*resolved_idx, (day, seg, start_sec));
            }
        }
    }

    // Build next ledger occurrences
    let mut next_occurrences = Vec::new();
    let mut new_entries = 0;
    let mut unchanged_entries = 0;
    let mut consumed_set: HashSet<String> = HashSet::new();

    for rrow in &resolved_rows {
        if !is_selected(rrow.row.record) {
            continue;
        }
        match &rrow.disposition {
            RowDisposition::Edit { target, .. } => {
                consumed_set.insert(target.clone());
            }
            RowDisposition::Replace { stored } => {
                consumed_set.insert(stored.id.clone());
            }
            _ => {}
        }
    }

    // Retain unconsumed stored occurrences
    for occ in &request.ledger.occurrences {
        if !consumed_set.contains(&occ.id) {
            next_occurrences.push(occ.clone());
        }
    }

    if !is_blocked {
        for (idx, rrow) in resolved_rows.iter().enumerate() {
            if !is_selected(rrow.row.record) {
                continue;
            }
            match &rrow.disposition {
                RowDisposition::New => {
                    new_entries += 1;
                    let (day, seg, start_sec) = assigned_placements.get(&idx).cloned().unwrap();
                    next_occurrences.push(Occurrence {
                        id: format!("{}:{}", rrow.fingerprint, rrow.ordinal),
                        fingerprint: rrow.fingerprint.clone(),
                        ordinal: rrow.ordinal,
                        source_civil_date: rrow.row.civil_date.clone(),
                        source_civil_minute: rrow.row.civil_time.clone(),
                        display_date: rrow.row.display_date.clone(),
                        display_weekday: rrow.row.display_weekday.clone(),
                        display_clock: rrow.row.display_clock.clone(),
                        source_zone_name: request.source_zone_name.to_owned(),
                        fold_side: rrow.fold_side.map(|f| match f {
                            FoldSide::Earlier => "Earlier".to_owned(),
                            FoldSide::Later => "Later".to_owned(),
                        }),
                        journal_zone_name: request.journal_zone_name.to_owned(),
                        journal_day: day,
                        segment_key: seg,
                        window_start_epoch: start_sec,
                        mood: rrow.row.mood.clone(),
                        activities: rrow.row.activities.clone(),
                        title: rrow.row.title.clone(),
                        body: rrow.row.body.clone(),
                        extras: rrow.row.extras.clone(),
                        edit_lineage: Vec::new(),
                    });
                }
                RowDisposition::Edit { stored, .. } => {
                    let (day, seg, start_sec) = assigned_placements.get(&idx).cloned().unwrap();
                    let mut lineage = stored.edit_lineage.clone();
                    lineage.push(stored.fingerprint.clone());
                    next_occurrences.push(Occurrence {
                        id: stored.id.clone(),
                        fingerprint: rrow.fingerprint.clone(),
                        ordinal: rrow.ordinal,
                        source_civil_date: rrow.row.civil_date.clone(),
                        source_civil_minute: rrow.row.civil_time.clone(),
                        display_date: rrow.row.display_date.clone(),
                        display_weekday: rrow.row.display_weekday.clone(),
                        display_clock: rrow.row.display_clock.clone(),
                        source_zone_name: request.source_zone_name.to_owned(),
                        fold_side: rrow.fold_side.map(|f| match f {
                            FoldSide::Earlier => "Earlier".to_owned(),
                            FoldSide::Later => "Later".to_owned(),
                        }),
                        journal_zone_name: request.journal_zone_name.to_owned(),
                        journal_day: day,
                        segment_key: seg,
                        window_start_epoch: start_sec,
                        mood: rrow.row.mood.clone(),
                        activities: rrow.row.activities.clone(),
                        title: rrow.row.title.clone(),
                        body: rrow.row.body.clone(),
                        extras: rrow.row.extras.clone(),
                        edit_lineage: lineage,
                    });
                }
                RowDisposition::Replace { stored } => {
                    let (day, seg, start_sec) = assigned_placements.get(&idx).cloned().unwrap();
                    let mut updated = (*stored).clone();
                    updated.source_zone_name = request.source_zone_name.to_owned();
                    updated.fold_side = rrow.fold_side.map(|f| match f {
                        FoldSide::Earlier => "Earlier".to_owned(),
                        FoldSide::Later => "Later".to_owned(),
                    });
                    updated.journal_zone_name = request.journal_zone_name.to_owned();
                    updated.journal_day = day;
                    updated.segment_key = seg;
                    updated.window_start_epoch = start_sec;
                    next_occurrences.push(updated);
                }
                RowDisposition::Matched { .. } | RowDisposition::KeepExisting { .. } => {
                    unchanged_entries += 1;
                }
                _ => {}
            }
        }
    }

    next_occurrences.sort_by(|a, b| a.id.cmp(&b.id));

    // Recompose note documents
    let mut files = Vec::new();
    let mut changed_placements_set: HashSet<(String, String)> = HashSet::new();
    let mut total_plan_bytes = 0usize;

    if !is_blocked {
        let mut occurrences_by_segment: BTreeMap<(String, String), Vec<&Occurrence>> =
            BTreeMap::new();
        for occ in &next_occurrences {
            occurrences_by_segment
                .entry((occ.journal_day.clone(), occ.segment_key.clone()))
                .or_default()
                .push(occ);
        }

        // Track prior occurrences by segment to detect diffs
        let mut prior_by_segment: BTreeMap<(String, String), Vec<&Occurrence>> = BTreeMap::new();
        for occ in &request.ledger.occurrences {
            prior_by_segment
                .entry((occ.journal_day.clone(), occ.segment_key.clone()))
                .or_default()
                .push(occ);
        }

        for (day_seg, occ_list) in &occurrences_by_segment {
            let mut sorted_occs: Vec<&Occurrence> = occ_list.clone();
            sort_occurrences(&mut sorted_occs);

            // Check if document changed compared to prior
            let prior_occs = prior_by_segment.get_mut(day_seg);
            let is_changed = match prior_occs {
                None => true,
                Some(prior_list) => {
                    sort_occurrences(prior_list);
                    if prior_list.len() != sorted_occs.len() {
                        true
                    } else {
                        prior_list
                            .iter()
                            .zip(sorted_occs.iter())
                            .any(|(p, n)| p.id != n.id || p.fingerprint != n.fingerprint)
                    }
                }
            };

            if is_changed {
                let (text, units, display_receipt) =
                    render_segment_notes(&sorted_occs, Some(request.ledger));

                total_plan_bytes = total_plan_bytes.saturating_add(text.len());
                if total_plan_bytes > MAX_PLAN_BYTES {
                    return Err(FileError::Limit(Limit::Plan));
                }

                changed_placements_set.insert(day_seg.clone());
                files.push(PlannedFile {
                    day: day_seg.0.clone(),
                    segment: day_seg.1.clone(),
                    contents: text,
                    units,
                    display_receipt,
                });
            }
        }

        // Also check if any prior segments are now vacated (e.g. moved or replaced)
        for prior_key in prior_by_segment.keys() {
            if !occurrences_by_segment.contains_key(prior_key) {
                changed_placements_set.insert(prior_key.clone());
                files.push(PlannedFile {
                    day: prior_key.0.clone(),
                    segment: prior_key.1.clone(),
                    contents: String::new(),
                    units: 0,
                    display_receipt: None,
                });
            }
        }

        files.sort_by(|a, b| (&a.day, &a.segment).cmp(&(&b.day, &b.segment)));
    }

    // Compute confirmation fingerprint
    let mut conf_preimage = Vec::new();
    conf_preimage.extend_from_slice(b"daylio.plan.v1\0");
    push_lp(&mut conf_preimage, request.source_zone_name.as_bytes());
    push_lp(&mut conf_preimage, request.journal_zone_name.as_bytes());

    let mut sorted_resolved: Vec<(usize, &ResolvedRow<'_>)> = resolved_rows
        .iter()
        .enumerate()
        .filter(|(_, r)| is_selected(r.row.record))
        .collect();

    sorted_resolved.sort_by(|(_, a), (_, b)| {
        a.row
            .civil_date
            .cmp(&b.row.civil_date)
            .then_with(|| a.row.civil_time.cmp(&b.row.civil_time))
            .then_with(|| a.fingerprint.cmp(&b.fingerprint))
            .then_with(|| a.ordinal.cmp(&b.ordinal))
    });

    for (orig_idx, rrow) in sorted_resolved {
        let (disposition_tag, target_id, candidate_ids) = match &rrow.disposition {
            RowDisposition::OutsideRange => ("outside_range", None, Vec::new()),
            RowDisposition::Omitted => ("omitted", None, Vec::new()),
            RowDisposition::Gap => ("gap", None, Vec::new()),
            RowDisposition::UnplacedFold => ("unplaced_fold", None, Vec::new()),
            RowDisposition::Conflict { candidates } => {
                let mut sorted_c = candidates.clone();
                sorted_c.sort();
                ("conflict", None, sorted_c)
            }
            RowDisposition::Matched { stored } => ("matched", Some(stored.id.as_str()), Vec::new()),
            RowDisposition::Replace { stored } => ("replace", Some(stored.id.as_str()), Vec::new()),
            RowDisposition::Edit { target, .. } => ("edit", Some(target.as_str()), Vec::new()),
            RowDisposition::KeepExisting { target } => {
                ("keep_existing", Some(target.as_str()), Vec::new())
            }
            RowDisposition::New => ("new", None, Vec::new()),
        };

        push_lp(&mut conf_preimage, disposition_tag.as_bytes());
        let occ_id = target_id
            .map(|s| s.to_owned())
            .unwrap_or_else(|| format!("{}:{}", rrow.fingerprint, rrow.ordinal));
        push_lp(&mut conf_preimage, occ_id.as_bytes());
        push_lp(&mut conf_preimage, rrow.fingerprint.as_bytes());

        if let Some((day, seg, _)) = assigned_placements.get(&orig_idx) {
            push_lp(&mut conf_preimage, format!("{day}/{seg}").as_bytes());
        } else if let RowDisposition::Matched { stored } = &rrow.disposition {
            push_lp(
                &mut conf_preimage,
                format!("{}/{}", stored.journal_day, stored.segment_key).as_bytes(),
            );
        } else {
            push_lp(&mut conf_preimage, b"unplaced");
        }

        if let Some(f) = rrow.fold_side {
            push_lp(
                &mut conf_preimage,
                match f {
                    FoldSide::Earlier => b"earlier",
                    FoldSide::Later => b"later",
                },
            );
        } else {
            push_lp(&mut conf_preimage, b"");
        }

        if let Some(tid) = target_id {
            push_lp(&mut conf_preimage, tid.as_bytes());
        } else {
            push_lp(&mut conf_preimage, b"");
        }

        for cid in candidate_ids {
            push_lp(&mut conf_preimage, cid.as_bytes());
        }

        if let RowDisposition::Replace { stored } = &rrow.disposition {
            push_lp(
                &mut conf_preimage,
                format!("{}/{}", stored.journal_day, stored.segment_key).as_bytes(),
            );
        } else {
            push_lp(&mut conf_preimage, b"");
        }
    }

    let confirmation: [u8; 32] = Sha256::digest(&conf_preimage).into();

    let size = if is_blocked {
        None
    } else {
        let mut recordings = BTreeSet::new();
        for (day, seg) in &changed_placements_set {
            recordings.insert(Recording {
                day: day.clone(),
                stream: STREAM.to_owned(),
                segment: seg.clone(),
            });
        }
        Some(ImportSize {
            recordings,
            skipped: request.omit.len(),
            other_units: None,
            listed_moves: None,
        })
    };

    let next_ledger = if is_blocked {
        request.ledger.clone()
    } else {
        Ledger {
            version: 1,
            occurrences: next_occurrences,
        }
    };

    Ok(Plan {
        confirmation,
        new_entries,
        unchanged_entries,
        changed_placements: changed_placements_set.len(),
        files: if is_blocked { Vec::new() } else { files },
        size,
        next_ledger,
        blockers,
    })
}

/// The order a recording's notes are written in.
fn written_order(a: &Occurrence, b: &Occurrence) -> std::cmp::Ordering {
    a.source_civil_date
        .cmp(&b.source_civil_date)
        .then_with(|| a.source_civil_minute.cmp(&b.source_civil_minute))
        .then_with(|| a.fingerprint.cmp(&b.fingerprint))
        .then_with(|| a.ordinal.cmp(&b.ordinal))
}

fn sort_occurrences(occs: &mut [&Occurrence]) {
    occs.sort_by(|a, b| written_order(a, b));
}

fn note_path(occ: &Occurrence) -> String {
    let title_stem = occ.title.replace(['\r', '\n'], " ");
    let trimmed_stem = title_stem.trim();
    if trimmed_stem.is_empty() {
        format!(
            "{} {}.md",
            occ.source_civil_date,
            occ.source_civil_minute.replace(':', "")
        )
    } else {
        // A title-only heading drops the clock. Several titled notes can
        // share one window, so the original clock stays on the heading.
        format!(
            "{} · {}.md",
            literal_markup(trimmed_stem),
            occ.display_clock.trim()
        )
    }
}

fn render_segment_notes(
    sorted_occs: &[&Occurrence],
    prior_ledger: Option<&Ledger>,
) -> (String, usize, Option<Vec<u8>>) {
    let mut note_entries = Vec::new();
    for occ in sorted_occs {
        let body_doc = render_occurrence_body(occ);

        let status = if !occ.edit_lineage.is_empty() {
            if let Some(ledger) = prior_ledger {
                let prior_occ = ledger.occurrences.iter().find(|prior| prior.id == occ.id);
                if let Some(prior) = prior_occ {
                    let prior_doc = render_occurrence_body(prior);
                    render_edit_document(&prior_doc.into_text(), &body_doc.clone().into_text())
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        };

        note_entries.push(NoteEntry {
            path: note_path(occ),
            status,
            body: body_doc,
        });
    }

    let rendered_doc = render_transcript_document(&note_entries);
    let display_receipt = rendered_doc.display_receipt_bytes().ok().flatten();
    let text = rendered_doc.into_text();
    (text, note_entries.len(), display_receipt)
}

/// Recompose journal chronicle files from placed occurrences.
///
/// Groups occurrences by `(journal_day, segment_key)`, sorts them by civil date/time
/// and fingerprint/ordinal, and renders transcript documents matching planner output.
pub fn render_placed(occurrences: &[Occurrence]) -> Vec<PlannedFile> {
    let mut by_segment: BTreeMap<(String, String), Vec<&Occurrence>> = BTreeMap::new();
    for occ in occurrences {
        by_segment
            .entry((occ.journal_day.clone(), occ.segment_key.clone()))
            .or_default()
            .push(occ);
    }
    let mut files = Vec::with_capacity(by_segment.len());
    for ((day, segment), mut occ_list) in by_segment {
        sort_occurrences(&mut occ_list);
        let (contents, units, display_receipt) = render_segment_notes(&occ_list, None);
        files.push(PlannedFile {
            day,
            segment,
            contents,
            units,
            display_receipt,
        });
    }
    files
}

/// What `note` is missing, to go after it: whatever `replaced`, the note it took the place of, has
/// that none of `occurrences` gives, and then each of those it doesn't have. For a note with an
/// entry that can't be read, whose words may be nowhere else. Empty when nothing is missing.
pub(super) fn missing_from(
    note: &str,
    replaced: Option<&str>,
    occurrences: &[Occurrence],
) -> String {
    let mut occurrences: Vec<&Occurrence> = occurrences.iter().collect();
    sort_occurrences(&mut occurrences);
    let note = unix_lines(note);
    let mut others = vec![unix_lines(replaced.unwrap_or_default())];
    let mut unmatched = vec![note.clone()];
    let mut absent = Vec::new();
    for occ in occurrences {
        take_note(&mut others, occ);
        if !take_note(&mut unmatched, occ) {
            absent.push(written(occ, render_occurrence_body(occ)));
        }
    }
    let has = |block: &str| {
        let ends =
            |after: &str| after.trim_matches('\n').is_empty() || after.starts_with(NEXT_NOTE);
        note.match_indices(block).any(|(at, _)| {
            (at == 0 || note[..at].ends_with("\n\n")) && ends(&note[at + block.len()..])
        })
    };
    let mut missing: Vec<String> = Vec::new();
    for text in others {
        for (index, block) in text.trim_matches('\n').split(NEXT_NOTE).enumerate() {
            let heading = if index == 0 { "" } else { "## " };
            let block = format!("{heading}{block}");
            if !block.trim().is_empty() && !has(&block) {
                missing.push(block);
            }
        }
    }
    missing.extend(absent);
    missing.join("\n\n")
}

/// What comes between one entry of a note and the next.
const NEXT_NOTE: &str = "\n\n## ";

fn unix_lines(text: &str) -> String {
    text.lines().collect::<Vec<_>>().join("\n")
}

/// Take `occ` out of the first of `texts` that has it whole, leaving what was on either side.
fn take_note(texts: &mut Vec<String>, occ: &Occurrence) -> bool {
    let heading = written(occ, Document::default());
    // An entry's own words can look like the next one's heading.
    let inside = written(occ, render_occurrence_body(occ))
        .matches(NEXT_NOTE)
        .count();
    for index in 0..texts.len() {
        let text = &texts[index];
        let found = text.match_indices(&heading).find_map(|(start, _)| {
            let end = text[start..]
                .match_indices(NEXT_NOTE)
                .map(|(at, _)| start + at)
                .chain([text.trim_end_matches('\n').len()])
                .nth(inside)?;
            let whole =
                (start == 0 || text[..start].ends_with('\n')) && is_note_of(&text[start..end], occ);
            whole.then_some((start, end))
        });
        if let Some((start, end)) = found {
            let after = text[end..].to_owned();
            texts[index].truncate(start);
            texts.insert(index + 1, after);
            return true;
        }
    }
    false
}

/// The import each note in one recording belongs to, from that recording's
/// records.
///
/// `notes` are the recording's notes as written, each from its heading to its
/// last line. Notes from several imports can share a recording. When they do,
/// every note has to be the one its record renders. `None` is a note whose
/// import the records don't show.
pub fn note_imports<'a>(notes: &[&str], records: &'a [StoredOccurrence]) -> Vec<Option<&'a str>> {
    let unknown = vec![None; notes.len()];
    let Some(first) = records.first() else {
        return unknown;
    };
    if notes.len() > records.len() {
        return unknown;
    }
    if records.iter().all(|r| r.import_id == first.import_id) {
        return vec![Some(first.import_id.as_str()); notes.len()];
    }
    let mut records: Vec<&StoredOccurrence> = records.iter().collect();
    records.sort_by(|a, b| written_order(&a.occurrence, &b.occurrence));
    let all_match = notes.len() == records.len()
        && notes
            .iter()
            .zip(&records)
            .all(|(note, record)| is_note_of(note, &record.occurrence));
    if !all_match {
        return unknown;
    }
    records
        .iter()
        .map(|record| Some(record.import_id.as_str()))
        .collect()
}

/// `occ` as a note on its own, with `body` for its words.
fn written(occ: &Occurrence, body: Document) -> String {
    let entry = NoteEntry {
        path: note_path(occ),
        status: None,
        body,
    };
    unix_lines(&render_transcript_document(&[entry]).into_text())
}

fn is_note_of(note: &str, occ: &Occurrence) -> bool {
    let whole = written(occ, render_occurrence_body(occ));
    if note == whole {
        return true;
    }
    // Until it's next written, an edited note says what changed between its
    // heading and its words.
    let heading = written(occ, Document::default());
    !occ.edit_lineage.is_empty()
        && whole.strip_prefix(&heading).is_some_and(|words| {
            note.strip_prefix(&heading)
                .is_some_and(|rest| rest.ends_with(words))
        })
}

/// [`note_imports`] compares stored notes with this, so changing what it writes
/// leaves the notes several imports already share without an import.
fn render_occurrence_body(occ: &Occurrence) -> Document {
    let mut doc = Document::default();
    if !occ.mood.is_empty() {
        doc.push_imported(Copy::DaylioMood {
            mood: literal_markup(&occ.mood),
        });
    }
    if !occ.activities.is_empty() {
        if !doc.is_empty() {
            doc.push_str("\n\n");
        }
        doc.push_imported(Copy::DaylioActivities {
            activities: literal_markup(&occ.activities),
        });
    }
    for (name, val) in &occ.extras {
        if !val.is_empty() {
            if !doc.is_empty() {
                doc.push_str("\n\n");
            }
            doc.push_imported(Copy::DaylioField {
                name: literal_markup(name),
                value: literal_markup(val),
            });
        }
    }
    if !occ.body.is_empty() {
        if !doc.is_empty() {
            doc.push_str("\n\n");
        }
        doc.push_str(&literal_markup(&occ.body));
    }
    doc
}

pub fn review_page(diary: &Diary, request: &PlanRequest<'_>, page_index: u32) -> ReviewPage {
    let mut all_review_rows = Vec::new();

    // Map each data record number to either failure or row
    let max_row_rec = diary.rows.iter().map(|r| r.record).max().unwrap_or(0);
    let max_fail_rec = diary
        .failures
        .iter()
        .map(|f| match f {
            super::RowFailure::FieldCount { record, .. }
            | super::RowFailure::LocalDate { record, .. }
            | super::RowFailure::LocalTime { record }
            | super::RowFailure::Gap { record } => *record,
        })
        .max()
        .unwrap_or(0);

    let total_records = max_row_rec.max(max_fail_rec);

    let rows_by_rec: HashMap<u64, &DiaryRow> = diary.rows.iter().map(|r| (r.record, r)).collect();
    let fails_by_rec: HashMap<u64, &super::RowFailure> = diary
        .failures
        .iter()
        .map(|f| {
            let rec = match f {
                super::RowFailure::FieldCount { record, .. }
                | super::RowFailure::LocalDate { record, .. }
                | super::RowFailure::LocalTime { record }
                | super::RowFailure::Gap { record } => *record,
            };
            (rec, f)
        })
        .collect();

    // Fingerprint counts for ordinal calculation
    let mut fp_counts: HashMap<String, usize> = HashMap::new();
    let mut ordinals_by_rec: HashMap<u64, usize> = HashMap::new();
    for row in &diary.rows {
        let fp = canonical_fingerprint(row);
        let count = fp_counts.entry(fp).or_insert(0);
        ordinals_by_rec.insert(row.record, *count);
        *count += 1;
    }

    // Stored occurrences indexed
    let mut stored_by_fp: HashMap<&str, Vec<&Occurrence>> = HashMap::new();
    for occ in &request.ledger.occurrences {
        stored_by_fp
            .entry(occ.fingerprint.as_str())
            .or_default()
            .push(occ);
    }
    for occurrences in stored_by_fp.values_mut() {
        occurrences.sort_by(|a, b| a.id.cmp(&b.id));
    }

    let mut stored_by_minute: HashMap<(&str, &str), Vec<&Occurrence>> = HashMap::new();
    for occ in &request.ledger.occurrences {
        stored_by_minute
            .entry((&occ.source_civil_date, &occ.source_civil_minute))
            .or_default()
            .push(occ);
    }

    // Exact matches across the diary to enforce candidate rule
    let mut paired_stored_ids: HashSet<&str> = HashSet::new();
    for row in &diary.rows {
        let fp = canonical_fingerprint(row);
        let ord = ordinals_by_rec.get(&row.record).copied().unwrap_or(0);
        if let Some(stored) = stored_by_fp.get(fp.as_str()).and_then(|list| list.get(ord)) {
            paired_stored_ids.insert(stored.id.as_str());
        }
    }

    for rec in 1..=total_records {
        if request.omit.contains(&rec) {
            let sample = rows_by_rec.get(&rec).map(|r| ReviewSample {
                title: r.sample_title.clone(),
                mood: r.sample_mood.clone(),
                activities: r.sample_activities.clone(),
                body: r.sample_body.clone(),
            });
            all_review_rows.push(ReviewRow {
                record: rec,
                kind: ReviewKind::Omitted,
                sample,
                targets: Vec::new(),
            });
            continue;
        }

        if fails_by_rec.contains_key(&rec) {
            all_review_rows.push(ReviewRow {
                record: rec,
                kind: ReviewKind::Failure,
                sample: None,
                targets: Vec::new(),
            });
            continue;
        }

        if let Some(row) = rows_by_rec.get(&rec) {
            let sample = Some(ReviewSample {
                title: row.sample_title.clone(),
                mood: row.sample_mood.clone(),
                activities: row.sample_activities.clone(),
                body: row.sample_body.clone(),
            });

            // Date range
            if is_outside_range(&row.civil_date, request.date_range) {
                all_review_rows.push(ReviewRow {
                    record: rec,
                    kind: ReviewKind::OutsideRange,
                    sample,
                    targets: Vec::new(),
                });
                continue;
            }

            // Time resolution
            let dt_parts: Vec<&str> = row.civil_date.split('-').collect();
            let tm_parts: Vec<&str> = row.civil_time.split(':').collect();
            let mut time_gap = false;
            let mut unplaced_fold = false;

            if dt_parts.len() == 3 && tm_parts.len() == 2 {
                let y: i32 = dt_parts[0].parse().unwrap_or(2000);
                let m: u32 = dt_parts[1].parse().unwrap_or(1);
                let d: u32 = dt_parts[2].parse().unwrap_or(1);
                let hr: u32 = tm_parts[0].parse().unwrap_or(0);
                let min: u32 = tm_parts[1].parse().unwrap_or(0);
                let civil_dt =
                    jiff::civil::date(y as i16, m as i8, d as i8).at(hr as i8, min as i8, 0, 0);
                match from_local(request.source_zone, civil_dt) {
                    LocalResult::Single(_) => {}
                    LocalResult::None => time_gap = true,
                    LocalResult::Ambiguous(_, _) => {
                        let fold_key = format!("{}T{}", row.civil_date, row.civil_time);
                        if !request.fold_choices.contains_key(&fold_key) {
                            unplaced_fold = true;
                        }
                    }
                }
            }

            if time_gap {
                all_review_rows.push(ReviewRow {
                    record: rec,
                    kind: ReviewKind::Gap,
                    sample,
                    targets: Vec::new(),
                });
                continue;
            }

            if unplaced_fold {
                all_review_rows.push(ReviewRow {
                    record: rec,
                    kind: ReviewKind::UnplacedFold,
                    sample,
                    targets: vec![
                        super::ReviewTarget {
                            id: format!("{}T{}#earlier", row.civil_date, row.civil_time),
                            prior: None,
                        },
                        super::ReviewTarget {
                            id: format!("{}T{}#later", row.civil_date, row.civil_time),
                            prior: None,
                        },
                    ],
                });
                continue;
            }

            // Check matching
            let fp = canonical_fingerprint(row);
            let ord = ordinals_by_rec.get(&rec).copied().unwrap_or(0);

            let exact_match = stored_by_fp
                .get(fp.as_str())
                .and_then(|list| list.get(ord).copied());

            let (kind, targets) = if let Some(stored) = exact_match {
                let has_replace = request.choices.iter().any(|c| match c {
                    Choice::Replace { occurrence } => occurrence == &stored.id,
                    _ => false,
                });
                let kind = if has_replace {
                    ReviewKind::Replace
                } else {
                    ReviewKind::Matched
                };
                let targets = vec![super::ReviewTarget {
                    id: stored.id.clone(),
                    prior: Some(ReviewSample {
                        title: truncate_sample(&stored.title, 240),
                        mood: truncate_sample(&stored.mood, 240),
                        activities: truncate_sample(&stored.activities, 240),
                        body: truncate_sample(&stored.body, 240),
                    }),
                }];
                (kind, targets)
            } else {
                let mut candidates: Vec<&Occurrence> = stored_by_minute
                    .get(&(&row.civil_date, &row.civil_time))
                    .map(|list| {
                        list.iter()
                            .filter(|occ| !paired_stored_ids.contains(occ.id.as_str()))
                            .copied()
                            .collect()
                    })
                    .unwrap_or_default();
                candidates.sort_by(|a, b| a.id.cmp(&b.id));

                if candidates.is_empty() {
                    (ReviewKind::New, Vec::new())
                } else {
                    let targets = candidates
                        .iter()
                        .map(|occ| super::ReviewTarget {
                            id: occ.id.clone(),
                            prior: Some(ReviewSample {
                                title: truncate_sample(&occ.title, 240),
                                mood: truncate_sample(&occ.mood, 240),
                                activities: truncate_sample(&occ.activities, 240),
                                body: truncate_sample(&occ.body, 240),
                            }),
                        })
                        .collect();
                    (ReviewKind::Conflict, targets)
                }
            };

            all_review_rows.push(ReviewRow {
                record: rec,
                kind,
                sample,
                targets,
            });
        }
    }

    let total_rows = all_review_rows.len() as u32;
    let page_len = REVIEW_PAGE_LEN as u32;
    let page_count = if total_rows == 0 {
        0
    } else {
        total_rows.div_ceil(page_len)
    };

    let start = (page_index as usize).saturating_mul(REVIEW_PAGE_LEN);
    let rows = if start < all_review_rows.len() {
        let end = (start + REVIEW_PAGE_LEN).min(all_review_rows.len());
        all_review_rows[start..end].to_vec()
    } else {
        Vec::new()
    };

    ReviewPage {
        page_index,
        page_count,
        total_rows,
        rows,
    }
}
