// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Speech evidence on the recognizer input timeline, before recording placement.

use solstone_core_format::unspaced::{Script, script};
use solstone_core_observe_audio::AudioReduction;
use unicode_normalization::{UnicodeNormalization, is_nfc};
use unicode_segmentation::UnicodeSegmentation;

use crate::acoustic_windows::BoundedWindow;

pub(crate) use solstone_core_speaker_id::writer::Precision;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SpeechSpan {
    /// Verbatim join fragment. Spaces belong to the recognizer adapter.
    pub(crate) text: String,
    pub(crate) start: f64,
    pub(crate) end: f64,
    pub(crate) probability: Option<f64>,
    pub(crate) precision: Precision,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Recognition {
    pub(crate) spans: Vec<SpeechSpan>,
    pub(crate) text: String,
}

/// Metadata retained in transcript headers for this backend.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ModelInfo {
    pub(crate) model: String,
    pub(crate) device: String,
    pub(crate) compute_type: String,
}

fn all_non_starters(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|ch| unicode_normalization::char::canonical_combining_class(ch) > 0)
}

/// Normalize recognition output to Unicode NFC without splitting canonical
/// combining sequences across adjacent same-precision spans.
///
/// Already-NFC ASCII/Latin/CJC streams take a zero-allocation fast path while
/// cross-token combining sequences (including multi-mark Myanmar CTC cascades
/// and non-starter-bridged triples) merge back to the last preceding starter
/// within the same precision so both `text` and the concatenation of `spans`
/// are canonical NFC, preserving `start == end` for merged `TokenOnset` spans.
pub(crate) fn normalize_recognition_nfc(mut recognition: Recognition) -> Recognition {
    let mut merged: Vec<SpeechSpan> = Vec::with_capacity(recognition.spans.len());
    for mut span in recognition.spans {
        if !is_nfc(&span.text) {
            span.text = span.text.nfc().collect();
        }
        let mut candidate = span;
        while !merged.is_empty()
            && candidate
                .text
                .chars()
                .next()
                .is_some_and(|first| !first.is_ascii())
        {
            let mut start_idx = merged.len();
            while start_idx > 0 && merged[start_idx - 1].precision == candidate.precision {
                start_idx -= 1;
                if !all_non_starters(&merged[start_idx].text) {
                    break;
                }
            }
            if start_idx == merged.len() {
                break;
            }
            let total_len: usize = merged[start_idx..]
                .iter()
                .map(|s| s.text.len())
                .sum::<usize>()
                + candidate.text.len();
            let mut joined = String::with_capacity(total_len);
            for prev in &merged[start_idx..] {
                joined.push_str(&prev.text);
            }
            joined.push_str(&candidate.text);
            if is_nfc(&joined) {
                break;
            }
            let all_token_onsets = candidate.precision == Precision::Token
                && candidate.start == candidate.end
                && merged[start_idx..].iter().all(|s| s.start == s.end);
            let merged_start = merged[start_idx].start;
            let merged_end = if all_token_onsets {
                merged_start
            } else {
                merged[start_idx..]
                    .iter()
                    .fold(candidate.end, |acc, s| acc.max(s.end))
            };
            let mut merged_prob = candidate.probability;
            for prev in &merged[start_idx..] {
                merged_prob = match (merged_prob, prev.probability) {
                    (Some(a), Some(b)) => Some(a.min(b)),
                    _ => None,
                };
            }
            merged.truncate(start_idx);
            candidate = SpeechSpan {
                text: joined.nfc().collect(),
                start: merged_start,
                end: merged_end,
                probability: merged_prob,
                precision: candidate.precision,
            };
        }
        merged.push(candidate);
    }
    recognition.spans = merged;
    if !is_nfc(&recognition.text) {
        recognition.text = recognition.text.nfc().collect();
    }
    recognition
}

/// O(1)-memory streaming Unicode NFC normalizer.
///
/// Buffers only the trailing UAX #29 extended grapheme cluster; every earlier
/// extended grapheme cluster boundary is a valid UAX #15 NFC boundary.
#[cfg(any(test, all(feature = "embedded", unix)))]
#[derive(Default)]
pub(crate) struct StreamingNfc {
    carry: String,
}

#[cfg(any(test, all(feature = "embedded", unix)))]
impl StreamingNfc {
    pub(crate) fn push<E>(
        &mut self,
        fragment: &str,
        mut emit: impl FnMut(&str) -> Result<(), E>,
    ) -> Result<(), E> {
        if fragment.is_empty() {
            return Ok(());
        }
        self.carry.push_str(fragment);
        let Some((last_offset, _)) = self.carry.grapheme_indices(true).next_back() else {
            return Ok(());
        };
        if last_offset == 0 {
            return Ok(());
        }
        let prefix = &self.carry[..last_offset];
        if is_nfc(prefix) {
            emit(prefix)?;
        } else {
            let normalized: String = prefix.nfc().collect();
            emit(&normalized)?;
        }
        self.carry.drain(..last_offset);
        Ok(())
    }

    pub(crate) fn finish<E>(self, mut emit: impl FnMut(&str) -> Result<(), E>) -> Result<(), E> {
        if self.carry.is_empty() {
            return Ok(());
        }
        if is_nfc(&self.carry) {
            emit(&self.carry)
        } else {
            let normalized: String = self.carry.nfc().collect();
            emit(&normalized)
        }
    }
}

/// Policy governing synthetic ASCII space insertion across window and
/// inter-interval seams where token 0 of the following window lost its leading
/// SentencePiece separator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SeamSpacing {
    /// Never insert synthetic spaces across window seams (Parakeet baseline).
    #[cfg(any(test, target_os = "linux", windows))]
    None,
    /// Always insert a space across non-overlapping/fallback/inter-interval seams
    /// unless whitespace is already present (space-delimited scripts).
    AlwaysSpace,
    /// Preserve unspaced Thai/Myanmar/Han/kana joins across seams while inserting a
    /// single space when Latin/ASCII word boundaries (or unspaced-script <->
    /// Latin transitions) meet across a non-overlapping, fallback, or
    /// inter-interval seam.
    MixedLatinWordBoundary,
}

/// Resolve the shared seam-spacing policy for a hosted speech v2 language tag.
///
/// Match the local adapter's seam policy. Transducers use mixed word boundaries
/// even for Indonesian, where the text uses Latin script.
pub(crate) fn seam_spacing_for_hosted_language(language_tag: &str) -> SeamSpacing {
    let primary = language_tag.split(['-', '_']).next().unwrap_or("");
    if primary.eq_ignore_ascii_case("th")
        || primary.eq_ignore_ascii_case("my")
        || primary.eq_ignore_ascii_case("zh")
        || primary.eq_ignore_ascii_case("ja")
        || primary.eq_ignore_ascii_case("id")
    {
        SeamSpacing::MixedLatinWordBoundary
    } else {
        SeamSpacing::AlwaysSpace
    }
}

/// Speech has no recognizer that writes Lao or Khmer. Burmese punctuation isn't
/// one of the letters: no space goes before it.
fn is_unspaced_script(ch: char) -> bool {
    matches!(
        script(ch),
        Some(Script::Thai | Script::Myanmar | Script::Han | Script::HanMark | Script::Kana)
    )
}

fn is_spaced_word_char(ch: char) -> bool {
    ch.is_alphanumeric() && !is_unspaced_script(ch)
}

pub(crate) fn needs_seam_space(spacing: SeamSpacing, left: &str, right: &str) -> bool {
    if left.is_empty()
        || right.is_empty()
        || left.ends_with(char::is_whitespace)
        || right.starts_with(char::is_whitespace)
    {
        return false;
    }
    match spacing {
        #[cfg(any(test, target_os = "linux", windows))]
        SeamSpacing::None => false,
        SeamSpacing::AlwaysSpace => true,
        SeamSpacing::MixedLatinWordBoundary => {
            let (Some(l), Some(r)) = (left.chars().next_back(), right.chars().next()) else {
                return false;
            };
            if unicode_normalization::char::is_combining_mark(r) {
                return false;
            }
            let ascii_clause_or_closing =
                matches!(l, '.' | ',' | '!' | '?' | ':' | ';' | ')' | ']' | '%');
            (is_spaced_word_char(l) && is_spaced_word_char(r))
                || (is_unspaced_script(l) && is_spaced_word_char(r))
                || (is_spaced_word_char(l) && is_unspaced_script(r))
                || (ascii_clause_or_closing && (r.is_alphabetic() || is_unspaced_script(r)))
        }
    }
}

/// Decode one retained interval across pre-planned [`BoundedWindow`] slices
/// using shared grapheme-aware overlap reconciliation, [`SeamSpacing`],
/// monotonic timestamp clamping, and Unicode NFC normalization.
pub(crate) fn recognize_planned_windows_with_spacing<E>(
    pcm: &[f32],
    windows: &[BoundedWindow],
    sample_rate: u32,
    seam_spacing: SeamSpacing,
    mut decode: impl FnMut(usize, BoundedWindow, &[f32]) -> Result<Recognition, E>,
) -> Result<Recognition, E> {
    if windows.is_empty() {
        return Ok(Recognition {
            spans: Vec::new(),
            text: String::new(),
        });
    }
    if windows.len() == 1 {
        let win = windows[0];
        return Ok(normalize_recognition_nfc(decode(
            0,
            win,
            &pcm[win.slice_start..win.slice_end],
        )?));
    }
    let rate = f64::from(sample_rate);
    let duration = pcm.len() as f64 / rate;
    let mut acc: Vec<AtomicUnit> = Vec::new();
    let mut min_left_idx = 0usize;
    for (idx, &window) in windows.iter().enumerate() {
        let recognition = decode(idx, window, &pcm[window.slice_start..window.slice_end])?;
        let origin = window.slice_start as f64 / rate;
        let placed = recognition
            .spans
            .into_iter()
            .map(|mut span| {
                span.start = (span.start + origin).clamp(0.0, duration);
                span.end = (span.end + origin).clamp(span.start, duration);
                span
            })
            .collect();
        let mut next_units = group_atomic_units(placed);
        if idx == 0 {
            acc = next_units;
        } else {
            let prev_win = windows[idx - 1];
            if prev_win.slice_end <= window.slice_start {
                // Non-overlapping windows share no PCM; never deduplicate across them.
                if !acc.is_empty() {
                    prepend_space_if_needed(seam_spacing, acc.last(), &mut next_units);
                }
                min_left_idx = acc.len();
                acc.extend(next_units);
            } else {
                min_left_idx = reconcile_overlap_pair(
                    &mut acc,
                    next_units,
                    prev_win,
                    window,
                    rate,
                    min_left_idx,
                    seam_spacing,
                );
            }
        }
    }

    let mut spans = Vec::new();
    let mut floor = 0.0_f64;
    for unit in acc {
        for mut span in unit.spans {
            span.start = span.start.clamp(floor, duration);
            span.end = span.end.clamp(span.start, duration);
            floor = span.start;
            spans.push(span);
        }
    }
    let text = spans
        .iter()
        .map(|s| s.text.as_str())
        .collect::<String>()
        .trim()
        .to_owned();
    Ok(normalize_recognition_nfc(Recognition { spans, text }))
}

fn prepend_space_if_needed(
    seam_spacing: SeamSpacing,
    prev_last: Option<&AtomicUnit>,
    next_units: &mut [AtomicUnit],
) {
    let Some(prev) = prev_last else {
        return;
    };
    let Some(first) = next_units.first_mut() else {
        return;
    };
    if !needs_seam_space(seam_spacing, &prev.text, &first.text) {
        return;
    }
    if let Some(first_span) = first.spans.first_mut() {
        first_span.text.insert(0, ' ');
    }
    first.text.insert(0, ' ');
}

#[derive(Clone, Debug)]
struct AtomicUnit {
    spans: Vec<SpeechSpan>,
    text: String,
    key: String,
    start: f64,
    end: f64,
}

fn has_grapheme_boundary(left: &str, right: &str) -> bool {
    if left.is_empty() || right.is_empty() {
        return true;
    }
    let split_at = left.len();
    let mut joined = String::with_capacity(left.len() + right.len());
    joined.push_str(left);
    joined.push_str(right);
    joined
        .grapheme_indices(true)
        .any(|(offset, _)| offset == split_at)
}

fn crosses_nfc_boundary(left: &str, right: &str) -> bool {
    if left.is_empty() || right.is_empty() {
        return false;
    }
    let Some(first) = right.chars().next() else {
        return false;
    };
    if unicode_normalization::char::is_combining_mark(first) {
        return true;
    }
    if first.is_ascii() {
        return false;
    }
    let mut joined: String = left.nfc().collect();
    joined.extend(right.nfc());
    !is_nfc(&joined)
}

fn group_atomic_units(spans: Vec<SpeechSpan>) -> Vec<AtomicUnit> {
    let mut units: Vec<AtomicUnit> = Vec::with_capacity(spans.len());
    for span in spans {
        if span.text.is_empty() {
            continue;
        }
        let extend_prev = units.last().is_some_and(|prev| {
            let same_precision = prev
                .spans
                .last()
                .is_some_and(|last| last.precision == span.precision);
            if !same_precision {
                return false;
            }
            // Keep Unicode combining marks (including Mc dependent vowel signs such as
            // Myanmar U+102C/U+102B that UAX #29 excludes from SpacingMark) and
            // cross-boundary canonical compositions attached to their preceding unit.
            !has_grapheme_boundary(&prev.text, &span.text)
                || crosses_nfc_boundary(&prev.text, &span.text)
        });
        if extend_prev {
            let prev = units.last_mut().expect("checked above");
            prev.end = prev.end.max(span.end);
            prev.text.push_str(&span.text);
            prev.spans.push(span);
        } else {
            let start = span.start;
            let end = span.end;
            let text = span.text.clone();
            units.push(AtomicUnit {
                spans: vec![span],
                text,
                key: String::new(),
                start,
                end,
            });
        }
    }
    for unit in &mut units {
        unit.key = unit.text.nfc().collect::<String>().trim().to_owned();
    }
    units
}

struct GraphemeEntry {
    cluster: String,
    unit_idx: usize,
    grapheme_idx_in_unit: usize,
    is_unit_start: bool,
    is_unit_end: bool,
    start_s: f64,
    end_s: f64,
}

const MAX_OVERLAP_GRAPHEMES: usize = 512;
const MAX_OVERLAP_DP_CELLS: usize = (MAX_OVERLAP_GRAPHEMES + 1) * (MAX_OVERLAP_GRAPHEMES + 1);

fn flatten_graphemes_bounded(
    units: &[AtomicUnit],
    idx_offset: usize,
    max_graphemes: usize,
) -> Option<Vec<GraphemeEntry>> {
    let mut entries = Vec::new();
    for (local_idx, unit) in units.iter().enumerate() {
        if unit.key.is_empty() {
            continue;
        }
        let remaining = max_graphemes.saturating_sub(entries.len());
        let clusters: Vec<&str> = unit
            .key
            .graphemes(true)
            .filter(|g| !g.chars().all(char::is_whitespace))
            .take(remaining.saturating_add(1))
            .collect();
        if clusters.len() > remaining {
            return None;
        }
        let total = clusters.len();
        for (ci, cluster) in clusters.into_iter().enumerate() {
            entries.push(GraphemeEntry {
                cluster: cluster.to_owned(),
                unit_idx: idx_offset + local_idx,
                grapheme_idx_in_unit: ci,
                is_unit_start: ci == 0,
                is_unit_end: ci + 1 == total,
                start_s: unit.start,
                end_s: unit.end,
            });
        }
    }
    Some(entries)
}

fn checked_overlap_dp_cells(
    left_len: usize,
    right_len: usize,
    max_cells: usize,
) -> Option<(usize, usize)> {
    if left_len == 0 || right_len == 0 {
        return None;
    }
    let rows = left_len.checked_add(1)?;
    let cols = right_len.checked_add(1)?;
    let cells = rows.checked_mul(cols)?;
    (cells <= max_cells).then_some((cols, cells))
}

fn trim_leading_non_ws_graphemes(unit: &mut AtomicUnit, mut to_drop: usize) -> bool {
    if to_drop == 0 {
        return !unit.spans.is_empty();
    }
    let mut kept_spans = Vec::new();
    for mut span in std::mem::take(&mut unit.spans) {
        if to_drop == 0 {
            kept_spans.push(span);
            continue;
        }
        let normalized: String = if is_nfc(&span.text) {
            span.text.clone()
        } else {
            span.text.nfc().collect()
        };
        let mut cut_byte = normalized.len();
        for (offset, cluster) in normalized.grapheme_indices(true) {
            if to_drop == 0 {
                cut_byte = offset;
                break;
            }
            if !cluster.chars().all(char::is_whitespace) {
                to_drop -= 1;
            }
        }
        if cut_byte < normalized.len() {
            span.text = normalized[cut_byte..].to_owned();
            if !span.text.is_empty() {
                kept_spans.push(span);
            }
        }
    }
    if kept_spans.is_empty() {
        return false;
    }
    unit.start = kept_spans[0].start;
    unit.end = kept_spans.last().expect("non-empty").end;
    unit.text = kept_spans.iter().map(|s| s.text.as_str()).collect();
    unit.key = unit.text.nfc().collect::<String>().trim().to_owned();
    unit.spans = kept_spans;
    true
}

fn reconcile_overlap_pair(
    acc: &mut Vec<AtomicUnit>,
    mut next_units: Vec<AtomicUnit>,
    prev_win: BoundedWindow,
    cur_win: BoundedWindow,
    rate: f64,
    min_left_idx: usize,
    seam_spacing: SeamSpacing,
) -> usize {
    const MAX_CANDIDATE_UNITS: usize = 256;
    const MATCH_BASE_SCORE: i32 = 10;
    const TIME_PENALTY_MAX: f64 = 3.0;
    const MISMATCH_PENALTY: i32 = -14;
    const GAP_PENALTY: i32 = -12;
    const SINGLE_ANCHOR_MAX_DT: f64 = 0.35;
    const SINGLE_ANCHOR_MAX_CUT_DIST: f64 = 0.50;

    let overlap_start_s = cur_win.slice_start as f64 / rate;
    let overlap_end_s = prev_win.slice_end as f64 / rate;
    let overlap_dur = (overlap_end_s - overlap_start_s).max(0.0);
    let cut_s = prev_win.committed_end as f64 / rate;
    let margin = overlap_dur.max(1.0);
    let max_shift = overlap_dur.max(1.0);

    let mut l_start = acc.len();
    for (i, unit) in acc.iter().enumerate().skip(min_left_idx) {
        if unit.end >= overlap_start_s - margin {
            l_start = i;
            break;
        }
    }
    if acc.len().saturating_sub(l_start) > MAX_CANDIDATE_UNITS {
        l_start = acc.len() - MAX_CANDIDATE_UNITS;
    }
    let l_start = l_start.max(min_left_idx);

    let mut r_end = 0usize;
    for (j, unit) in next_units.iter().enumerate() {
        if unit.start <= overlap_end_s + margin || unit.start <= cut_s {
            r_end = j + 1;
        }
    }
    let r_end = r_end.min(MAX_CANDIDATE_UNITS);

    if let (Some(lg), Some(rg)) = (
        flatten_graphemes_bounded(&acc[l_start..], l_start, MAX_OVERLAP_GRAPHEMES),
        flatten_graphemes_bounded(&next_units[..r_end], 0, MAX_OVERLAP_GRAPHEMES),
    ) && let Some((cols, cells)) =
        checked_overlap_dp_cells(lg.len(), rg.len(), MAX_OVERLAP_DP_CELLS)
    {
        let n = lg.len();
        let m = rg.len();
        let mut dp = vec![0_i32; cells];
        let mut bt = vec![0_u8; cells]; // 1=diag, 2=up, 3=left
        let mut best_score = 0_i32;
        let mut best_pos: Option<(usize, usize)> = None;
        let mut best_dist = f64::INFINITY;

        for i in 1..=n {
            let g1 = &lg[i - 1];
            for j in 1..=m {
                let g2 = &rg[j - 1];
                let idx = i * cols + j;
                let dt = (g1.start_s - g2.start_s).abs();
                let matched = g1.cluster == g2.cluster && dt <= max_shift;
                let diag = dp[(i - 1) * cols + (j - 1)]
                    + if matched {
                        MATCH_BASE_SCORE - ((dt / max_shift) * TIME_PENALTY_MAX).round() as i32
                    } else {
                        MISMATCH_PENALTY
                    };
                let up = dp[(i - 1) * cols + j] + GAP_PENALTY;
                let left = dp[i * cols + (j - 1)] + GAP_PENALTY;

                let mut v = 0_i32;
                let mut b = 0_u8;
                if diag > v {
                    v = diag;
                    b = 1;
                }
                if up > v {
                    v = up;
                    b = 2;
                }
                if left > v {
                    v = left;
                    b = 3;
                }
                dp[idx] = v;
                bt[idx] = b;
                if v > 0 {
                    let dist = ((g1.start_s + g2.start_s) * 0.5 - cut_s).abs();
                    if v > best_score || (v == best_score && dist < best_dist) {
                        best_score = v;
                        best_pos = Some((i, j));
                        best_dist = dist;
                    }
                }
            }
        }

        let mut matches = Vec::new();
        if let Some((mut i, mut j)) = best_pos {
            while i > 0 && j > 0 && dp[i * cols + j] > 0 {
                match bt[i * cols + j] {
                    1 => {
                        let g1 = &lg[i - 1];
                        let g2 = &rg[j - 1];
                        if g1.cluster == g2.cluster && (g1.start_s - g2.start_s).abs() <= max_shift
                        {
                            matches.push((i - 1, j - 1));
                        }
                        i -= 1;
                        j -= 1;
                    }
                    2 => i -= 1,
                    3 => j -= 1,
                    _ => break,
                }
            }
            matches.reverse();
        }

        let lexical_matches: Vec<(usize, usize)> = matches
            .iter()
            .copied()
            .filter(|&(li, _)| lg[li].cluster.chars().any(char::is_alphanumeric))
            .collect();
        // The word-timed, space-delimited decoder has no partial BPE units.
        let whole_words = seam_spacing == SeamSpacing::AlwaysSpace
            && acc
                .last()
                .and_then(|unit| unit.spans.last())
                .is_some_and(|span| span.precision == Precision::Word)
            && next_units
                .first()
                .and_then(|unit| unit.spans.first())
                .is_some_and(|span| span.precision == Precision::Word);
        let reliable = if lexical_matches.len() >= 2 {
            true
        } else if lexical_matches.len() == 1 {
            let (li, rj) = lexical_matches[0];
            let g1 = &lg[li];
            let g2 = &rg[rj];
            let word_end = |g: &GraphemeEntry, unit: &AtomicUnit| {
                g.is_unit_end
                    || (whole_words
                        && unit
                            .key
                            .strip_prefix(&g.cluster)
                            .is_some_and(|rest| !rest.chars().any(char::is_alphanumeric)))
            };
            g1.is_unit_start
                && word_end(g1, &acc[g1.unit_idx])
                && g2.is_unit_start
                && word_end(g2, &next_units[g2.unit_idx])
                && (g1.start_s - g2.start_s).abs() <= SINGLE_ANCHOR_MAX_DT
                && ((g1.start_s + g2.start_s) * 0.5 - cut_s).abs() <= SINGLE_ANCHOR_MAX_CUT_DIST
        } else {
            false
        };

        if reliable {
            // (distance_to_cut, rank: 0=after_match / 1=before_match, keep_left, skip_right)
            let mut candidates: Vec<(f64, u8, usize, usize)> = Vec::new();
            for &(li, rj) in &matches {
                let g1 = &lg[li];
                let g2 = &rg[rj];
                if g1.is_unit_end && g2.is_unit_end {
                    let dist = ((g1.end_s + g2.end_s) * 0.5 - cut_s).abs();
                    candidates.push((dist, 0, g1.unit_idx + 1, g2.unit_idx + 1));
                }
                if g1.is_unit_start && g2.is_unit_start {
                    let u_left = g1.unit_idx;
                    let u_right = g2.unit_idx;
                    let drops_leading_space = u_left > 0
                        && acc[u_left].text.starts_with(char::is_whitespace)
                        && !next_units[u_right].text.starts_with(char::is_whitespace);
                    if whole_words {
                        // An overlapping word may gain sentence punctuation in either
                        // window. Keep the complete form and its original interval.
                        let left = &acc[u_left].key;
                        let right = &next_units[u_right].key;
                        let dist = ((g1.start_s + g2.start_s) * 0.5 - cut_s).abs();
                        if left
                            .strip_prefix(right)
                            .is_some_and(|s| !s.is_empty() && !s.chars().any(char::is_alphanumeric))
                        {
                            candidates.push((dist, 0, u_left + 1, u_right + 1));
                        } else {
                            candidates.push((dist, 1, u_left, u_right));
                        }
                    } else if !drops_leading_space {
                        let dist = ((g1.start_s + g2.start_s) * 0.5 - cut_s).abs();
                        candidates.push((dist, 1, u_left, u_right));
                    }
                }
            }
            if let Some(&(_, _, keep_left, skip_right)) = candidates
                .iter()
                .min_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)))
            {
                let keep_left = keep_left.max(min_left_idx);
                acc.truncate(keep_left);
                if whole_words {
                    prepend_space_if_needed(
                        seam_spacing,
                        acc.last(),
                        &mut next_units[skip_right..],
                    );
                }
                acc.extend(next_units.into_iter().skip(skip_right));
                return keep_left;
            }

            // Staggered partial-overlap BPE with zero shared unit boundaries:
            // if the matched run is a suffix of a left unit and a prefix of a right unit,
            // trim the matched grapheme prefix from that right unit at a grapheme boundary.
            if let (Some(&(first_li, first_rj)), Some(&(last_li, last_rj))) =
                (matches.first(), matches.last())
                && !whole_words
                && lg[last_li].is_unit_end
                && rg[first_rj].is_unit_start
            {
                let _ = first_li;
                let keep_left = (lg[last_li].unit_idx + 1).max(min_left_idx);
                let right_unit_idx = rg[last_rj].unit_idx;
                let matched_graphemes_in_right_unit = rg[last_rj].grapheme_idx_in_unit + 1;
                acc.truncate(keep_left);
                let mut right_iter = next_units.into_iter().skip(right_unit_idx);
                if let Some(mut boundary_unit) = right_iter.next()
                    && trim_leading_non_ws_graphemes(
                        &mut boundary_unit,
                        matched_graphemes_in_right_unit,
                    )
                {
                    acc.push(boundary_unit);
                }
                acc.extend(right_iter);
                return keep_left;
            }
        }
    }

    // Fallback: cut strictly at AtomicUnit boundaries at prev_win.committed_end.
    let mut keep_left = min_left_idx;
    while keep_left < acc.len() {
        let sample = (acc[keep_left].start * rate).round() as usize;
        if sample < prev_win.committed_end {
            keep_left += 1;
        } else {
            break;
        }
    }
    let mut skip_right = 0usize;
    while skip_right < next_units.len() {
        let sample = (next_units[skip_right].start * rate).round() as usize;
        if cur_win.owns(sample) {
            break;
        }
        skip_right += 1;
    }
    acc.truncate(keep_left);
    if keep_left > 0 && skip_right == 0 {
        prepend_space_if_needed(seam_spacing, acc.last(), &mut next_units);
    }
    acc.extend(next_units.into_iter().skip(skip_right));
    keep_left
}

const PAUSE_SECONDS: f64 = 0.8;
/// A silence this long starts a new statement in every script and precision.
/// Word-precision speech outside the pause-aware scripts keeps short pauses
/// inside a sentence, but a turn ending in a comma must not run on across a
/// long silence. Silence reduction cuts only gaps longer than this.
const LONG_PAUSE_SECONDS: f64 = 2.0;
const MAX_STATEMENT_GRAPHEMES: usize = 80;

/// State shared by the in-memory and streaming statement builders. Only the final
/// extended grapheme is carried across recognizer fragments.
#[derive(Default)]
pub(crate) struct StatementBoundary {
    last_cluster: String,
    graphemes: usize,
    previous_end: f64,
    last_precision: Option<Precision>,
    ended: bool,
    /// The previous fragments end in a digit and a dot, as in `2.500` or `3.14`.
    after_digit_dot: bool,
    uses_pause: bool,
}

/// Whether a pause can end a statement in this writing. Kana alone doesn't say so.
fn uses_pause(c: char) -> bool {
    // Devanagari and Telugu.
    matches!(c, '\u{0900}'..='\u{097f}' | '\u{0c00}'..='\u{0c7f}')
        || matches!(
            script(c),
            Some(Script::Thai | Script::Myanmar | Script::MyanmarPunctuation | Script::Han)
        )
}

fn is_trailing_punctuation_only(text: &str) -> bool {
    let trimmed = text.trim();
    !trimmed.is_empty()
        && trimmed.chars().all(|c| {
            matches!(
                c,
                '.' | ','
                    | '!'
                    | '?'
                    | ':'
                    | ';'
                    | ')'
                    | ']'
                    | '}'
                    | '。'
                    | '，'
                    | '！'
                    | '？'
                    | '、'
                    | '：'
                    | '；'
                    | '”'
                    | '’'
                    | '」'
                    | '』'
                    | '）'
                    | '》'
                    | '】'
                    | '।'
                    | '॥'
                    | '။'
                    | '၊'
                    | '؟'
                    | '،'
                    | '؛'
            )
        })
}

impl StatementBoundary {
    /// Return true when this fragment starts the next statement. Pause decisions
    /// use original-recording seconds even while downstream embeddings need PCM
    /// coordinates from before silence reduction.
    pub(crate) fn observe(&mut self, span: &SpeechSpan, mapping: Option<&AudioReduction>) -> bool {
        let start = mapping.map_or(span.start, |m| m.restore_timestamp(span.start));
        let end = mapping.map_or(span.end, |m| {
            if span.start == span.end {
                m.restore_timestamp(span.end)
            } else {
                m.restore_end_timestamp(span.end)
            }
        });
        let pause_aware = span.precision == Precision::Token || span.text.chars().any(uses_pause);
        // A BPE model may emit several fragments for one space-delimited word.
        // At the length limit carry that word to its next boundary. Scripts
        // normally written without spaces can break at a grapheme. Japanese goes on
        // to the next kanji, where a word usually starts, and not between kana.
        let length_boundary = span.precision != Precision::Token
            || span.text.starts_with(char::is_whitespace)
            || self.last_cluster.ends_with(char::is_whitespace)
            || span.text.chars().next().is_some_and(|c| {
                matches!(
                    script(c),
                    Some(Script::Thai | Script::Myanmar | Script::Han)
                )
            });
        let prev_len = self.last_cluster.len();
        let mut joined = std::mem::take(&mut self.last_cluster);
        joined.push_str(&span.text);
        let mut cluster_count: usize = 0;
        let mut boundary = false;
        let mut tail = "";
        for (offset, cluster) in joined.grapheme_indices(true) {
            boundary |= offset == prev_len;
            cluster_count += 1;
            tail = cluster;
        }
        let trailing_punct_only = is_trailing_punctuation_only(&span.text);
        // A digit joined to `2.` without a space continues the number.
        let continues_number = self.after_digit_dot && span.text.starts_with(char::is_numeric);
        // Keep Unicode combining marks (including Myanmar Mc dependent vowel and
        // visarga signs U+102B/U+102C/U+1038 that UAX #29 treats as GCB=Other)
        // and cross-boundary canonical compositions attached to their syllable.
        if prev_len > 0 && crosses_nfc_boundary(&joined[..prev_len], &span.text) {
            boundary = false;
        }
        let should_break = self.last_precision.is_some_and(|previous| {
            previous != span.precision
                || previous == Precision::Segment
                || (!trailing_punct_only
                    && boundary
                    && ((self.ended && !continues_number)
                        || start - self.previous_end >= LONG_PAUSE_SECONDS
                        || ((pause_aware || self.uses_pause)
                            && (start - self.previous_end >= PAUSE_SECONDS
                                || (length_boundary
                                    && self.graphemes >= MAX_STATEMENT_GRAPHEMES)))))
        });
        self.graphemes = if should_break {
            span.text.graphemes(true).count()
        } else {
            self.graphemes + cluster_count.saturating_sub(usize::from(prev_len > 0))
        };
        let mut ending = joined.chars().rev();
        self.after_digit_dot =
            ending.next() == Some('.') && ending.next().is_some_and(char::is_numeric);
        self.last_cluster = tail.to_owned();
        self.previous_end = end;
        self.last_precision = Some(span.precision);
        self.uses_pause = pause_aware || (!should_break && self.uses_pause);
        let span_ends_sentence = span.text.trim_end().ends_with(['.', '?', '!', '؟'])
            || span
                .text
                .trim_end()
                .trim_end_matches(['”', '’', '」', '』', '）'])
                .ends_with(['。', '！', '？', '।', '॥', '။']);
        self.ended = (!should_break && trailing_punct_only && self.ended) || span_ends_sentence;
        should_break
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::acoustic_windows::AcousticWindows;
    use solstone_core_observe_audio::SAMPLE_RATE;

    /// Plan and decode one interval the way a backend does.
    fn recognize_windows_with_spacing<E>(
        pcm: &[f32],
        limits: AcousticWindows,
        seam_spacing: SeamSpacing,
        mut decode: impl FnMut(&[f32]) -> Result<Recognition, E>,
    ) -> Result<Recognition, E> {
        recognize_planned_windows_with_spacing(
            pcm,
            &limits.plan(pcm.len()),
            SAMPLE_RATE,
            seam_spacing,
            |_, _, window| decode(window),
        )
    }

    fn recognize_windows<E>(
        pcm: &[f32],
        limits: AcousticWindows,
        decode: impl FnMut(&[f32]) -> Result<Recognition, E>,
    ) -> Result<Recognition, E> {
        recognize_windows_with_spacing(pcm, limits, SeamSpacing::None, decode)
    }

    fn fragment(text: &str, start: f64) -> SpeechSpan {
        SpeechSpan {
            text: text.to_owned(),
            start,
            end: start + 0.1,
            probability: None,
            precision: Precision::Token,
        }
    }

    fn onset(text: &str, at: f64) -> SpeechSpan {
        SpeechSpan {
            text: text.to_owned(),
            start: at,
            end: at,
            probability: None,
            precision: Precision::Token,
        }
    }

    fn assert_monotonic_and_in_bounds(spans: &[SpeechSpan], duration: f64) {
        let mut prev_start = 0.0_f64;
        for span in spans {
            assert!(
                span.start >= prev_start && span.start <= span.end && span.end <= duration,
                "span {span:?} violated monotonicity/bounds (prev={prev_start}, duration={duration})"
            );
            prev_start = span.start;
        }
    }

    #[test]
    fn continuous_audio_respects_each_call_limit_and_discards_a_failed_prefix() {
        let cap = 15 * SAMPLE_RATE as usize;
        let audio = vec![0.1; 300 * SAMPLE_RATE as usize];
        let policy = AcousticWindows::bounded(cap, SAMPLE_RATE as usize).unwrap();
        let plan = policy.plan(audio.len());
        let mut calls = 0;
        let result = recognize_windows(&audio, policy, |pcm| {
            let window = plan[calls];
            calls += 1;
            assert!(pcm.len() <= cap);
            let mut spans = Vec::new();
            for second in 0..300 {
                let sample = second * SAMPLE_RATE as usize;
                if (window.slice_start..window.slice_end).contains(&sample) {
                    let relative = (sample - window.slice_start) as f64 / f64::from(SAMPLE_RATE);
                    spans.push(fragment(&format!(" {second}"), relative));
                }
            }
            Ok::<_, ()>(Recognition {
                text: String::new(),
                spans,
            })
        })
        .unwrap();
        assert_eq!(result.spans.len(), 300);
        for (second, span) in result.spans.into_iter().enumerate() {
            assert_eq!(
                (span.text, span.start),
                (format!(" {second}"), second as f64)
            );
        }
        for failing in [2, plan.len()] {
            let mut calls = 0;
            let error = recognize_windows(&audio, policy, |_| {
                calls += 1;
                if calls == failing {
                    return Err("call failed");
                }
                Ok(Recognition {
                    spans: vec![fragment("partial", 0.1)],
                    text: "partial".into(),
                })
            })
            .unwrap_err();
            assert_eq!((calls, error), (failing, "call failed"));
        }
    }

    #[test]
    fn a_word_starting_at_the_very_end_is_kept_there() {
        let limits = AcousticWindows::bounded(64_000, 24_000).unwrap();
        let audio = vec![0.0; 96_001];
        let end = audio.len() as f64 / f64::from(SAMPLE_RATE);
        let origin = limits.plan(audio.len())[1].slice_start as f64 / f64::from(SAMPLE_RATE);
        let mut calls = 0;
        let result = recognize_windows(&audio, limits, |_| {
            calls += 1;
            Ok::<_, ()>(Recognition {
                text: String::new(),
                spans: vec![if calls == 1 {
                    onset("early", 0.5)
                } else {
                    onset(" tail", end - origin)
                }],
            })
        })
        .unwrap();
        assert_eq!(calls, 2);
        assert_eq!(result.text, "early tail");
        assert_eq!(result.spans[1].start, end);
        assert_eq!(result.spans[1].end, end);
    }

    #[test]
    fn overlap_reconciliation_prevents_duplication_drops_and_split_graphemes() {
        let sr = SAMPLE_RATE as usize;

        // 1. Multi-token forward onset shift (+0.62 s across 14.25 s cut) emits phrase once.
        let policy_15s = AcousticWindows::bounded(15 * sr, (1.5 * sr as f64) as usize).unwrap();
        let audio_20s = vec![0.1; 20 * sr];
        let mut idx = 0;
        let res = recognize_windows(&audio_20s, policy_15s, |_| {
            idx += 1;
            if idx == 1 {
                Ok::<_, ()>(Recognition {
                    text: String::new(),
                    spans: vec![
                        onset(" దానికి", 13.50),
                        onset(" ఏది", 13.80),
                        onset(" కావాలో", 14.10),
                        onset(" అటువంటిది", 14.45),
                    ],
                })
            } else {
                // Window 2 starts at 13.50 s; same tokens shifted +0.62 s.
                Ok(Recognition {
                    text: String::new(),
                    spans: vec![
                        onset(" దానికి", 0.62),
                        onset(" ఏది", 0.92),
                        onset(" కావాలో", 1.22),
                        onset(" అటువంటిది", 1.57),
                        onset(" మనం", 2.10),
                    ],
                })
            }
        })
        .unwrap();
        assert_eq!(res.text, "దానికి ఏది కావాలో అటువంటిది మనం");
        assert_monotonic_and_in_bounds(&res.spans, 20.0);

        // 2. Reverse onset shift (left 11.28 s >= 11.25 s, right 11.22 s < 11.25 s) avoids drop.
        let policy_12s = AcousticWindows::bounded(12 * sr, (1.5 * sr as f64) as usize).unwrap();
        let audio_16s = vec![0.1; 16 * sr];
        let mut idx = 0;
        let res = recognize_windows(&audio_16s, policy_12s, |_| {
            idx += 1;
            if idx == 1 {
                Ok::<_, ()>(Recognition {
                    text: String::new(),
                    spans: vec![onset("เหตุ", 11.00), onset("ผล", 11.28), onset(" แต่", 11.55)],
                })
            } else {
                // Window 2 starts at 10.50 s.
                Ok(Recognition {
                    text: String::new(),
                    spans: vec![
                        onset("เหตุ", 0.48),
                        onset("ผล", 0.72),
                        onset(" แต่", 1.00),
                        onset("ก็เป็น", 1.25),
                    ],
                })
            }
        })
        .unwrap();
        assert_eq!(res.text, "เหตุผล แต่ก็เป็น");
        assert_monotonic_and_in_bounds(&res.spans, 16.0);

        // 3. Single-char seam duplication with right-side punctuation preserved (`信封` + `，`).
        let mut idx = 0;
        let res = recognize_windows(&audio_16s, policy_12s, |_| {
            idx += 1;
            if idx == 1 {
                Ok::<_, ()>(Recognition {
                    text: String::new(),
                    spans: vec![
                        onset("箱", 10.60),
                        onset("内", 10.80),
                        onset("信", 11.05),
                        onset("封", 11.22),
                        onset("。", 11.70),
                    ],
                })
            } else {
                Ok(Recognition {
                    text: String::new(),
                    spans: vec![
                        onset("箱", 0.12),
                        onset("内", 0.32),
                        onset("信", 0.56),
                        onset("封", 0.78),
                        onset("，", 1.02),
                        onset("还", 1.30),
                    ],
                })
            }
        })
        .unwrap();
        assert_eq!(res.text, "箱内信封，还");
        assert_monotonic_and_in_bounds(&res.spans, 16.0);

        // 4. Split Myanmar grapheme cluster (`င`+`်`+`း`, `ဘ`+`ေ`+`ာ`) kept intact in both
        //    aligned and unmatched fallback modes.
        let mut idx = 0;
        let res = recognize_windows(&audio_16s, policy_12s, |_| {
            idx += 1;
            if idx == 1 {
                Ok::<_, ()>(Recognition {
                    text: String::new(),
                    spans: vec![
                        onset("က", 11.10),
                        onset("ြ", 11.12),
                        onset("ေ", 11.14),
                        onset("ာ", 11.18),
                        onset("င", 11.20),
                        onset("်", 11.24),
                        onset("း", 11.28),
                    ],
                })
            } else {
                Ok(Recognition {
                    text: String::new(),
                    spans: vec![
                        onset("က", 0.61),
                        onset("ြ", 0.63),
                        onset("ေ", 0.65),
                        onset("ာ", 0.69),
                        onset("င", 0.72),
                        onset("်", 0.76),
                        onset("း", 0.80),
                        onset("တ", 0.95),
                    ],
                })
            }
        })
        .unwrap();
        assert_eq!(res.text, "ကြောင်းတ");
        assert!(!res.text.contains("််"));
        assert_monotonic_and_in_bounds(&res.spans, 16.0);

        // Fallback (disagreeing overlap text): combining marks stay attached to base consonant.
        let mut idx = 0;
        let res = recognize_windows(&audio_16s, policy_12s, |_| {
            idx += 1;
            if idx == 1 {
                Ok::<_, ()>(Recognition {
                    text: String::new(),
                    spans: vec![onset("ဘ", 11.24), onset("ေ", 11.28), onset("ာ", 11.32)],
                })
            } else {
                Ok(Recognition {
                    text: String::new(),
                    spans: vec![onset("က", 0.90), onset("ိ", 0.94), onset("ု", 0.98)],
                })
            }
        })
        .unwrap();
        assert_eq!(res.text, "ဘောကို");
        assert_monotonic_and_in_bounds(&res.spans, 16.0);
    }

    #[test]
    fn overlap_reconciliation_edge_cases_bpe_spaces_zero_overlap_and_guards() {
        let sr = SAMPLE_RATE as usize;
        let policy_12s = AcousticWindows::bounded(12 * sr, (1.5 * sr as f64) as usize).unwrap();
        let audio_16s = vec![0.1; 16 * sr];

        // 1. Cross-window BPE re-segmentation with shared outer boundaries.
        let mut idx = 0;
        let res = recognize_windows(&audio_16s, policy_12s, |_| {
            idx += 1;
            if idx == 1 {
                Ok::<_, ()>(Recognition {
                    text: String::new(),
                    spans: vec![onset("ที่ผ่าน", 11.10), onset("มา", 11.28)],
                })
            } else {
                Ok(Recognition {
                    text: String::new(),
                    spans: vec![onset("ที่", 0.62), onset("ผ่านมา", 0.72), onset("แล้ว", 1.10)],
                })
            }
        })
        .unwrap();
        assert_eq!(res.text, "ที่ผ่านมาแล้ว");
        assert_monotonic_and_in_bounds(&res.spans, 16.0);

        // 2. Staggered partial-overlap BPE with zero shared unit boundaries (`ที่ผ่าน` vs `ผ่านมา`).
        let mut idx = 0;
        let res = recognize_windows(&audio_16s, policy_12s, |_| {
            idx += 1;
            if idx == 1 {
                Ok::<_, ()>(Recognition {
                    text: String::new(),
                    spans: vec![onset("ที่ผ่าน", 11.15)],
                })
            } else {
                Ok(Recognition {
                    text: String::new(),
                    spans: vec![onset("ผ่านมา", 0.72), onset("แล้ว", 1.15)],
                })
            }
        })
        .unwrap();
        assert_eq!(res.text, "ที่ผ่านมาแล้ว");
        assert_monotonic_and_in_bounds(&res.spans, 16.0);

        // 3. Space-prefixed right-window-initial token preserves single inter-word space on tie.
        let mut idx = 0;
        let res = recognize_windows(&audio_16s, policy_12s, |_| {
            idx += 1;
            if idx == 1 {
                Ok::<_, ()>(Recognition {
                    text: String::new(),
                    spans: vec![onset("Hello", 10.90), onset(" world", 11.25)],
                })
            } else {
                Ok(Recognition {
                    text: String::new(),
                    spans: vec![onset("world", 0.75), onset(" today", 1.10)],
                })
            }
        })
        .unwrap();
        assert_eq!(res.text, "Hello world today");
        assert_monotonic_and_in_bounds(&res.spans, 16.0);

        // 4. Right-lagging timestamps preserve spliced text order and clamp monotonically.
        let mut idx = 0;
        let res = recognize_windows(&audio_16s, policy_12s, |_| {
            idx += 1;
            if idx == 1 {
                Ok::<_, ()>(Recognition {
                    text: String::new(),
                    spans: vec![onset("A", 11.10), onset("B", 11.26)],
                })
            } else {
                Ok(Recognition {
                    text: String::new(),
                    spans: vec![
                        onset("A", 0.56),
                        onset("B", 0.68),
                        onset("C", 0.72), // 11.22 < 11.26
                        onset("D", 0.90),
                    ],
                })
            }
        })
        .unwrap();
        assert_eq!(res.text, "ABCD");
        assert_monotonic_and_in_bounds(&res.spans, 16.0);

        // 5. Reliability-guard negative twins: distant 1-char coincidence and standalone Unicode
        //    punctuation (`。`, `။`) must NOT splice across unrelated text.
        let mut idx = 0;
        let res = recognize_windows(&audio_16s, policy_12s, |_| {
            idx += 1;
            if idx == 1 {
                Ok::<_, ()>(Recognition {
                    text: String::new(),
                    spans: vec![onset("甲", 10.50), onset("。", 11.24), onset("乙", 11.60)],
                })
            } else {
                Ok(Recognition {
                    text: String::new(),
                    spans: vec![onset("。", 0.75), onset("丙", 0.85), onset("甲", 1.10)],
                })
            }
        })
        .unwrap();
        assert_eq!(res.text, "甲。。丙甲");
        assert_monotonic_and_in_bounds(&res.spans, 16.0);

        // 6. Zero-overlap (`overlap == 0`) bypasses deduplication so repeated words survive.
        let zero_ov = AcousticWindows::bounded(12 * sr, 0).unwrap();
        let mut idx = 0;
        let res = recognize_windows(&audio_16s, zero_ov, |_| {
            idx += 1;
            if idx == 1 {
                Ok::<_, ()>(Recognition {
                    text: String::new(),
                    spans: vec![onset(" again", 11.80)],
                })
            } else {
                Ok(Recognition {
                    text: String::new(),
                    spans: vec![onset(" again", 0.15)],
                })
            }
        })
        .unwrap();
        assert_eq!(res.text, "again again");
        assert_eq!(res.spans.len(), 2);
        assert_monotonic_and_in_bounds(&res.spans, 16.0);

        // 7. 3+ windows including empty middle window honor min_left_idx without rewriting earlier seam.
        let audio_28s = vec![0.1; 28 * sr];
        let mut idx = 0;
        let res = recognize_windows(&audio_28s, policy_12s, |_| {
            idx += 1;
            match idx {
                1 => Ok::<_, ()>(Recognition {
                    text: String::new(),
                    spans: vec![onset("start", 2.0), onset(" mid", 11.20)],
                }),
                2 => Ok(Recognition {
                    text: String::new(),
                    spans: vec![],
                }),
                _ => Ok(Recognition {
                    text: String::new(),
                    spans: vec![onset(" mid", 0.30), onset(" end", 2.00)],
                }),
            }
        })
        .unwrap();
        assert_eq!(res.text, "start mid end");
        assert_monotonic_and_in_bounds(&res.spans, 28.0);

        // 8. Parakeet parity: single-window <= 290 s untouched; > 290 s word seam dedups cleanly.
        let short_audio = vec![0.1; 10 * sr];
        let expected = Recognition {
            text: "Hello world.".into(),
            spans: vec![
                SpeechSpan {
                    text: "Hello".into(),
                    start: 0.5,
                    end: 0.9,
                    probability: Some(0.95),
                    precision: Precision::Word,
                },
                SpeechSpan {
                    text: " world.".into(),
                    start: 1.0,
                    end: 1.5,
                    probability: Some(0.99),
                    precision: Precision::Word,
                },
            ],
        };
        let single = recognize_windows(&short_audio, AcousticWindows::PARAKEET, |_| {
            Ok::<_, ()>(expected.clone())
        })
        .unwrap();
        assert_eq!(single, expected);

        let long_audio = vec![0.1; 305 * sr];
        let mut idx = 0;
        let multi = recognize_windows(&long_audio, AcousticWindows::PARAKEET, |_| {
            idx += 1;
            if idx == 1 {
                Ok::<_, ()>(Recognition {
                    text: String::new(),
                    spans: vec![
                        SpeechSpan {
                            text: "before".into(),
                            start: 238.4,
                            end: 238.7,
                            probability: Some(0.9),
                            precision: Precision::Word,
                        },
                        SpeechSpan {
                            text: " seam".into(),
                            start: 238.9,
                            end: 239.2,
                            probability: Some(0.9),
                            precision: Precision::Word,
                        },
                    ],
                })
            } else {
                // Window 2 starts at 238.0 s; cut is at 239.0 s.
                Ok(Recognition {
                    text: String::new(),
                    spans: vec![
                        SpeechSpan {
                            text: "before".into(),
                            start: 0.45,
                            end: 0.75,
                            probability: Some(0.9),
                            precision: Precision::Word,
                        },
                        SpeechSpan {
                            text: " seam".into(),
                            start: 1.05,
                            end: 1.35,
                            probability: Some(0.9),
                            precision: Precision::Word,
                        },
                        SpeechSpan {
                            text: " after.".into(),
                            start: 1.50,
                            end: 1.90,
                            probability: Some(0.9),
                            precision: Precision::Word,
                        },
                    ],
                })
            }
        })
        .unwrap();
        assert_eq!(multi.text, "before seam after.");
        assert_monotonic_and_in_bounds(&multi.spans, 305.0);
    }

    #[test]
    fn nfc_boundary_normalizes_cross_token_combining_sequences_and_streaming() {
        // Cross-token Myanmar non-NFC: `သည်` (ends U+103A) + `့` (U+1037) with EMPTY text.
        let rec = normalize_recognition_nfc(Recognition {
            text: String::new(),
            spans: vec![
                SpeechSpan {
                    text: "သည်".into(),
                    start: 1.0,
                    end: 1.2,
                    probability: Some(0.9),
                    precision: Precision::Token,
                },
                SpeechSpan {
                    text: "\u{1037}".into(),
                    start: 1.2,
                    end: 1.3,
                    probability: Some(0.8),
                    precision: Precision::Token,
                },
            ],
        });
        assert_eq!(rec.spans.len(), 1);
        assert!(is_nfc(&rec.spans[0].text));
        assert_eq!(rec.spans[0].text, "သည\u{1037}\u{103A}");
        assert_eq!((rec.spans[0].start, rec.spans[0].end), (1.0, 1.3));
        assert_eq!(rec.spans[0].probability, Some(0.8));

        // Cross-token Latin combining accent: `e` + `\u{0301}` -> `é`.
        let latin = normalize_recognition_nfc(Recognition {
            text: "cafe\u{0301}".into(),
            spans: vec![fragment("cafe", 0.0), fragment("\u{0301}", 0.1)],
        });
        assert_eq!(latin.text, "caf\u{00E9}");
        assert_eq!(latin.spans.len(), 1);
        assert_eq!(latin.spans[0].text, "caf\u{00E9}");

        // Already-NFC spans stay unmerged.
        let clean = normalize_recognition_nfc(Recognition {
            text: "hello world".into(),
            spans: vec![fragment("hello", 0.0), fragment(" world", 0.2)],
        });
        assert_eq!(clean.spans.len(), 2);

        // StreamingNfc matches whole-string NFC across cross-token and shrinking UTF-8 cases.
        let mut streamed = String::new();
        let mut nfc = StreamingNfc::default();
        for part in ["  e", "\u{0301} ", "သည်", "\u{1037}  "] {
            nfc.push(part, |chunk| {
                streamed.push_str(chunk);
                Ok::<_, ()>(())
            })
            .unwrap();
        }
        nfc.finish(|chunk| {
            streamed.push_str(chunk);
            Ok::<_, ()>(())
        })
        .unwrap();
        assert!(is_nfc(&streamed));
        assert_eq!(streamed.trim(), "é သည\u{1037}\u{103A}");
    }

    #[test]
    fn native_sentence_endings_pauses_and_graphemes() {
        for ender in ["。", "？", "！", "।", "॥", "။"] {
            let mut state = StatementBoundary::default();
            assert!(!state.observe(&fragment(&format!("音{ender}"), 0.0), None));
            assert!(state.observe(&fragment("声", 0.2), None));
        }
        let mut state = StatementBoundary::default();
        assert!(!state.observe(&fragment("ก", 0.0), None));
        assert!(!state.observe(&fragment("ิ", 2.0), None));
        assert!(state.observe(&fragment("น", 4.0), None));
        let mut state = StatementBoundary::default();
        assert!(!state.observe(&fragment(&"中".repeat(80), 0.0), None));
        assert!(state.observe(&fragment("文", 0.1), None));
        let mut state = StatementBoundary::default();
        assert!(!state.observe(&fragment(&"a".repeat(80), 0.0), None));
        assert!(!state.observe(&fragment("bc", 0.2), None));
        assert!(state.observe(&fragment(" def", 0.3), None));
        let mut state = StatementBoundary::default();
        let word = |text, start| SpeechSpan {
            precision: Precision::Word,
            ..fragment(text, start)
        };
        assert!(!state.observe(&word(" long", 0.0), None));
        assert!(state.observe(&word(" pause", 5.0), None));
        // An Arabic question, and an answer right after it.
        let mut state = StatementBoundary::default();
        assert!(!state.observe(&word(" وصلت؟", 0.0), None));
        assert!(state.observe(&word(" نعم،", 0.3), None));
        assert!(!state.observe(&word(" وصلت", 0.6), None));
    }

    #[test]
    fn a_long_silence_starts_a_statement_and_a_short_pause_does_not() {
        let word = |text: &str, start: f64| SpeechSpan {
            text: text.to_owned(),
            start,
            end: start + 0.3,
            probability: None,
            precision: Precision::Word,
        };
        // Neither script is pause-aware, and the first word ends in a comma, so
        // only the silence can start a statement.
        for (first, next) in [
            (" well,", " then"),
            (" 그래서,", " 이제"),
            (" لكن،", " الآن"),
        ] {
            for gap in [0.8, 1.5, 1.9] {
                let mut state = StatementBoundary::default();
                assert!(!state.observe(&word(first, 0.0), None));
                assert!(
                    !state.observe(&word(next, 0.3 + gap), None),
                    "{first} {gap}"
                );
            }
            for gap in [2.1, 3.0] {
                let mut state = StatementBoundary::default();
                assert!(!state.observe(&word(first, 0.0), None));
                assert!(state.observe(&word(next, 0.3 + gap), None), "{first} {gap}");
            }
        }
        // A combining mark after a long silence stays on its letter.
        let mut state = StatementBoundary::default();
        assert!(!state.observe(&word(" e", 0.0), None));
        assert!(!state.observe(&word("\u{0301}", 3.3), None));
        // Trailing punctuation after a long silence attaches. Its sentence end, not
        // the silence, starts the next statement.
        let mut state = StatementBoundary::default();
        assert!(!state.observe(&word(" word,", 0.0), None));
        assert!(!state.observe(&word(".", 3.3), None));
        assert!(state.observe(&word(" next", 3.8), None));
    }

    #[test]
    fn the_long_silence_is_measured_in_original_recording_time() {
        use solstone_core_observe_audio::{VadResult, reduce_audio};
        // Speech at 0-10 s and 14-20 s: the 4 s gap is cut to 1 s on each side.
        let vad = VadResult {
            duration_s: 20.0,
            speech_duration_s: 16.0,
            has_speech: true,
            speech_segments: vec![(0.0, 10.0), (14.0, 20.0)],
            noisy_rms: None,
            noisy_s: 0.0,
            loud_windows: 0,
            speech_loud_windows: 0,
        };
        let audio = vec![0.0_f32; 20 * SAMPLE_RATE as usize];
        let (_, reduction) = reduce_audio(&audio, &vad).expect("the gap is reduced");
        let word = |text: &str, start: f64, end: f64| SpeechSpan {
            text: text.to_owned(),
            start,
            end,
            probability: None,
            precision: Precision::Word,
        };
        // Reduced times: 1.2 s apart, but about 3 s apart once restored.
        let okay = word(" okay,", 10.0, 10.4);
        let right = word(" right", 11.6, 12.0);
        let mut restored = StatementBoundary::default();
        assert!(!restored.observe(&okay, Some(&reduction)));
        assert!(restored.observe(&right, Some(&reduction)));
        let mut reduced = StatementBoundary::default();
        assert!(!reduced.observe(&okay, None));
        assert!(!reduced.observe(&right, None));
    }

    #[test]
    fn a_dot_inside_a_number_does_not_end_the_statement() {
        let split_before = |fragments: &[&str]| -> Vec<usize> {
            let mut state = StatementBoundary::default();
            fragments
                .iter()
                .enumerate()
                .filter(|(index, text)| state.observe(&fragment(text, *index as f64 * 0.1), None))
                .map(|(index, _)| index)
                .collect()
        };
        assert_eq!(
            split_before(&[
                " Rp", "2", ".", "5", "0", "0", ".", "0", "0", "0", ".", " Besok"
            ]),
            [11]
        );
        assert_eq!(split_before(&[" 3.", "14", " meter"]), [0_usize; 0]);
        // A spaced number after a sentence that ends in a number starts a new statement.
        assert_eq!(split_before(&[" 20", "26", ".", " 3", " orang"]), [3]);
        assert_eq!(split_before(&[" selesai", ".", "5"]), [2]);
    }

    #[test]
    fn mixed_latin_seam_spacing_preserves_english_spaces_and_unspaced_thai_han() {
        // Direct boundary predicate checks.
        assert!(needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "Wild",
            "Card"
        ));
        assert!(needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "ค่า",
            "pH"
        ));
        assert!(needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "pH",
            "ของ"
        ));
        assert!(needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "模型",
            "PyTorch"
        ));
        assert!(!needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "เหตุ",
            "ผล"
        ));
        assert!(!needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "中文",
            "测试"
        ));
        assert!(!needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "ค่า ",
            "pH"
        ));
        assert!(!needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "Wild",
            "."
        ));
        assert!(!needs_seam_space(SeamSpacing::None, "Wild", "Card"));

        // Non-overlapping 2-window seam (zero overlap): English "Wild" | "Card" keeps space,
        // Thai "เหตุ" | "ผล" stays unspaced, Han "中文" | "测试" stays unspaced.
        let policy_zero = AcousticWindows::bounded(16_000, 0).unwrap();
        let pcm_2s = vec![0.0_f32; 32_000];

        let mut call = 0usize;
        let rec_en = recognize_windows_with_spacing(
            &pcm_2s,
            policy_zero,
            SeamSpacing::MixedLatinWordBoundary,
            |_| {
                call += 1;
                if call == 1 {
                    Ok::<_, ()>(Recognition {
                        text: "ค่า Wild".to_owned(),
                        spans: vec![fragment("ค่า", 0.1), fragment(" Wild", 0.6)],
                    })
                } else {
                    Ok(Recognition {
                        text: "Card ของ".to_owned(),
                        spans: vec![fragment("Card", 0.1), fragment(" ของ", 0.5)],
                    })
                }
            },
        )
        .unwrap();
        assert_eq!(rec_en.text, "ค่า Wild Card ของ");

        let mut call_th = 0usize;
        let rec_th = recognize_windows_with_spacing(
            &pcm_2s,
            policy_zero,
            SeamSpacing::MixedLatinWordBoundary,
            |_| {
                call_th += 1;
                if call_th == 1 {
                    Ok::<_, ()>(Recognition {
                        text: "เหตุ".to_owned(),
                        spans: vec![fragment("เหตุ", 0.5)],
                    })
                } else {
                    Ok(Recognition {
                        text: "ผล".to_owned(),
                        spans: vec![fragment("ผล", 0.2)],
                    })
                }
            },
        )
        .unwrap();
        assert_eq!(rec_th.text, "เหตุผล");

        let mut call_zh = 0usize;
        let rec_zh = recognize_windows_with_spacing(
            &pcm_2s,
            policy_zero,
            SeamSpacing::MixedLatinWordBoundary,
            |_| {
                call_zh += 1;
                if call_zh == 1 {
                    Ok::<_, ()>(Recognition {
                        text: "中文".to_owned(),
                        spans: vec![fragment("中文", 0.5)],
                    })
                } else {
                    Ok(Recognition {
                        text: "测试".to_owned(),
                        spans: vec![fragment("测试", 0.2)],
                    })
                }
            },
        )
        .unwrap();
        assert_eq!(rec_zh.text, "中文测试");

        // Overlapping 2-window seam (1.5 s overlap) with English phrase crossing cut +
        // BPE subword continuation ("f"+"er"+"n"): overlap alignment preserves "Wild Card"
        // AND keeps BPE subword "fern" unsplit.
        let policy_ov = AcousticWindows::bounded(64_000, 24_000).unwrap(); // 4s win, 1.5s ov -> win0 [0..4s], win1 [2.5..6.5s], cut at 3.25s
        let pcm_6s = vec![0.0_f32; 96_000];
        let mut call_ov = 0usize;
        let rec_ov = recognize_windows_with_spacing(
            &pcm_6s,
            policy_ov,
            SeamSpacing::MixedLatinWordBoundary,
            |_| {
                call_ov += 1;
                if call_ov == 1 {
                    Ok::<_, ()>(Recognition {
                        text: "ซื้อบัตร Wild Card".to_owned(),
                        spans: vec![
                            fragment("ซื้อบัตร", 1.0),
                            fragment(" Wild", 2.8),
                            fragment(" Card", 3.3),
                        ],
                    })
                } else {
                    Ok(Recognition {
                        text: "Wild Card fern".to_owned(),
                        spans: vec![
                            fragment("Wild", 0.3),  // global 2.8s (leading space stripped as token 0)
                            fragment(" Card", 0.8), // global 3.3s
                            fragment(" f", 1.2),    // global 3.7s
                            fragment("er", 1.3),    // BPE continuation: must NOT gain a space
                            fragment("n", 1.4),
                        ],
                    })
                }
            },
        )
        .unwrap();
        assert_eq!(rec_ov.text, "ซื้อบัตร Wild Card fern");

        // Fallback cut (zero overlap anchor matches) on English boundary inserts single space
        // while keeping Thai fallback unspaced.
        let mut call_fb = 0usize;
        let rec_fb = recognize_windows_with_spacing(
            &pcm_6s,
            policy_ov,
            SeamSpacing::MixedLatinWordBoundary,
            |_| {
                call_fb += 1;
                if call_fb == 1 {
                    Ok::<_, ()>(Recognition {
                        text: "Wild".to_owned(),
                        spans: vec![fragment("Wild", 2.9)],
                    })
                } else {
                    Ok(Recognition {
                        text: "Card".to_owned(),
                        spans: vec![fragment("Card", 1.0)], // global 3.5s >= cut 3.25s -> skip_right == 0
                    })
                }
            },
        )
        .unwrap();
        assert_eq!(rec_fb.text, "Wild Card");

        // Punctuation-terminated Latin, closing delimiters, and non-ASCII Latin insert a single
        // seam space while preserving decimals, thousands separators, and CJK/Thai unspaced seams.
        assert!(needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "Hello.",
            "world"
        ));
        assert!(needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "Hello.",
            "你好"
        ));
        assert!(needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "Hello!",
            "สวัสดี"
        ));
        assert!(needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "10%",
            "off"
        ));
        assert!(needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "(AI)",
            "ของ"
        ));
        assert!(needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "café",
            "latte"
        ));
        assert!(!needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "3.",
            "5"
        ));
        assert!(!needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "1,",
            "000"
        ));
        assert!(!needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "你好。",
            "世界"
        ));
        assert!(!needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "สวัสดี",
            "ครับ"
        ));
    }

    #[test]
    fn speech_reads_its_scripts_from_the_shared_table() {
        // Burmese, with its newest block, and Chinese as far as search reads it.
        for letter in "กကꧠꩠ\u{116d0}本々かカｶ\u{30000}\u{33479}".chars() {
            assert!(is_unspaced_script(letter), "{letter}");
        }
        for other in "aя가ກក၊။・".chars() {
            assert!(!is_unspaced_script(other), "{other}");
        }
        for letter in "अతกက၊။\u{116d0}本\u{33479}".chars() {
            assert!(uses_pause(letter), "{letter}");
        }
        for other in "aかカ々가ກ".chars() {
            assert!(!uses_pause(other), "{other}");
        }
    }

    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    #[test]
    fn the_speech_program_joins_the_chinese_characters_the_table_has() {
        use solstone_core_speech_wire::protocol::AdapterKind;
        use solstone_core_speech_wire::text::normalize_sherpa_output_for_adapter;
        let joins = |letter: char| {
            let text = format!("中 {letter}");
            let tokens = [text.clone()];
            let adapter = AdapterKind::SherpaZipformerTransducerV1;
            let read =
                normalize_sherpa_output_for_adapter(adapter, &text, &tokens, &[0.0], &[], 16_000);
            !read.unwrap().text.contains(' ')
        };
        // The program is built apart from the journal, and its list ends here.
        for letter in ('\0'..='\u{323af}').filter(|letter| letter.is_alphabetic()) {
            assert_eq!(
                joins(letter),
                matches!(script(letter), Some(Script::Han | Script::HanMark)),
                "U+{:04X}",
                u32::from(letter)
            );
        }
    }

    #[test]
    fn trailing_punctuation_after_pause_attaches_instead_of_orphaning_statement() {
        let mut state = StatementBoundary::default();
        // Utterance word at 8.64s followed by 0.84s trailing silence before sentence-final `。`
        // must attach `。` to the utterance rather than creating an orphan `"。"` statement.
        assert!(!state.observe(&onset("表", 8.28), None));
        assert!(!state.observe(&onset("示", 8.64), None));
        assert!(!state.observe(&onset("。", 9.48), None));
        // Closing quote after `。` also stays attached and preserves `ended = true`.
        assert!(!state.observe(&onset("”", 9.52), None));
        // Next spoken token starts a new statement cleanly.
        assert!(state.observe(&onset("所", 12.87), None));
        // Opening quote after sentence end still starts a new statement.
        assert!(!state.observe(&onset("。", 13.20), None));
        assert!(state.observe(&onset("「", 13.40), None));
    }

    #[test]
    fn burmese_starter_bounded_nfc_seam_spacing_and_statement_boundary_guards() {
        // 1. Starter-bounded NFC merges non-starter-bridged triples and 3-mark Myanmar CTC
        //    cascades while preserving start == end on TokenOnset spans and end.max() on intervals.
        let onset_triple = normalize_recognition_nfc(Recognition {
            text: "i\u{0329}\u{0306}".into(),
            spans: vec![
                onset("i", 0.04),
                onset("\u{0329}", 0.06),
                onset("\u{0306}", 0.08),
            ],
        });
        assert_eq!(onset_triple.spans.len(), 1);
        assert_eq!(onset_triple.spans[0].text, "\u{012D}\u{0329}");
        assert!(is_nfc(&onset_triple.spans[0].text));
        assert_eq!(
            (onset_triple.spans[0].start, onset_triple.spans[0].end),
            (0.04, 0.04),
            "merged TokenOnset spans must preserve start == end"
        );

        let interval_triple = normalize_recognition_nfc(Recognition {
            text: "i\u{0329}\u{0306}".into(),
            spans: vec![
                fragment("i", 0.04),
                fragment("\u{0329}", 0.06),
                fragment("\u{0306}", 0.08),
            ],
        });
        assert_eq!(interval_triple.spans.len(), 1);
        assert_eq!(interval_triple.spans[0].text, "\u{012D}\u{0329}");
        assert!((interval_triple.spans[0].start - 0.04).abs() < 1e-9);
        assert!((interval_triple.spans[0].end - 0.18).abs() < 1e-9);

        for (raw, expected) in [
            (
                vec![
                    onset("က", 0.10),
                    onset("\u{103A}", 0.12),
                    onset("\u{103A}", 0.14),
                    onset("\u{1037}", 0.16),
                ],
                "က\u{1037}\u{103A}\u{103A}",
            ),
            (
                vec![
                    onset("က", 0.10),
                    onset("\u{103A}", 0.12),
                    onset("\u{1039}", 0.14),
                    onset("\u{1037}", 0.16),
                ],
                "က\u{1037}\u{103A}\u{1039}",
            ),
        ] {
            let rec = normalize_recognition_nfc(Recognition {
                text: String::new(),
                spans: raw,
            });
            let joined: String = rec.spans.iter().map(|s| s.text.as_str()).collect();
            assert!(is_nfc(&joined), "joined must be NFC: {joined:?}");
            assert_eq!(joined, expected);
            for span in &rec.spans {
                assert_eq!(span.start, span.end, "TokenOnset end must remain == start");
            }
        }

        // 2. Myanmar seam spacing: unspaced Myanmar+Myanmar, spaced around Latin, no space before
        //    Myanmar punctuation (U+104A/U+104B) or combining marks; AlwaysSpace untouched.
        assert!(!needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "မြန်မာ",
            "ဘာသာ"
        ));
        assert!(needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "မြန်မာ",
            "USGS"
        ));
        assert!(needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "USGS",
            "မြန်မာ"
        ));
        assert!(needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "USGS",
            "Apple"
        ));
        assert!(!needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "USGS",
            "။"
        ));
        assert!(!needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "USGS",
            "၊"
        ));
        assert!(!needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "USGS",
            "\u{103A}"
        ));
        assert!(!needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "100%",
            "\u{102C}"
        ));
        assert!(needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "100%",
            "မြန်မာ"
        ));
        assert!(needs_seam_space(SeamSpacing::AlwaysSpace, "USGS", "။"));

        // 3. StatementBoundary::observe at >= 80 graphemes never splits Myanmar Mc dependent
        //    vowel/visarga signs (U+102C/U+102B/U+1038) or non-NFC reorderings mid-syllable,
        //    and keeps Myanmar sentence ender U+104B attached to its sentence.
        for mark in ["\u{102C}", "\u{102B}", "\u{1038}"] {
            let mut st = StatementBoundary::default();
            assert!(!st.observe(&onset(&format!("{}သေ", "က".repeat(79)), 0.0), None));
            assert!(
                !st.observe(&onset(mark, 0.22), None),
                "Myanmar Mc mark {mark:?} must not open a new statement mid-syllable"
            );
            assert!(
                st.observe(&onset("တ", 0.30), None),
                "next syllable after {mark:?} must break cleanly"
            );
        }
        {
            let mut st = StatementBoundary::default();
            assert!(!st.observe(&onset(&format!("{}သည\u{103A}", "က".repeat(78)), 0.0), None));
            assert!(
                !st.observe(&onset("\u{1037}", 0.22), None),
                "non-NFC Myanmar combining mark must not break mid-syllable at length limit"
            );
            assert!(st.observe(&onset("တ", 0.30), None));
        }
        {
            let mut st = StatementBoundary::default();
            assert!(!st.observe(&onset(&"က".repeat(80), 0.0), None));
            assert!(
                !st.observe(&onset("။", 0.2), None),
                "U+104B must remain attached to its sentence at length limit"
            );
            assert!(
                st.observe(&onset("တ", 0.3), None),
                "next syllable after U+104B must start the next statement"
            );
        }
    }

    #[test]
    fn fallback_cut_at_skip_right_gt_zero_preserves_mid_word_bpe_continuation() {
        // 4 s windows with 1.5 s overlap: win0 [0..4s], win1 [2.5..6.0s], cut at 3.25 s.
        // Zero reliable lexical overlap between windows forces fallback cut. Window 1
        // has a pre-cut token at 2.7 s (< 3.25 s) followed by a mid-word continuation
        // fragment "er" at 3.4 s (skip_right == 1 > 0); reconciliation must NOT insert
        // a synthetic space before "er".
        let plan = AcousticWindows::bounded(64_000, 24_000)
            .unwrap()
            .plan(96_000);
        assert_eq!(plan.len(), 2);
        let pcm = vec![0.0_f32; 96_000];
        let rec = recognize_planned_windows_with_spacing(
            &pcm,
            &plan,
            16_000,
            SeamSpacing::MixedLatinWordBoundary,
            |idx, _, _| {
                if idx == 0 {
                    Ok::<_, ()>(Recognition {
                        text: "pow".to_owned(),
                        spans: vec![fragment("pow", 3.1)],
                    })
                } else {
                    Ok(Recognition {
                        text: "pre er".to_owned(),
                        spans: vec![
                            fragment("pre", 0.2), // global 2.7 s < cut 3.25 s (dropped -> skip_right = 1)
                            fragment("er", 0.9), // global 3.4 s >= cut 3.25 s (mid-word BPE continuation)
                        ],
                    })
                }
            },
        )
        .unwrap();
        assert_eq!(rec.text, "power");
    }

    #[test]
    fn hosted_seam_spacing_normalization_and_burmese_joins() {
        for tag in [
            "th", "TH", "th-TH", "my", "MY", "my-MM", "zh", "zh-Hans", "zh-hans", "ZH-CN", "zh_CN",
            "ja", "ja-JP", "id", "id-ID",
        ] {
            assert_eq!(
                seam_spacing_for_hosted_language(tag),
                SeamSpacing::MixedLatinWordBoundary,
                "tag {tag:?} must use MixedLatinWordBoundary"
            );
        }
        for tag in ["te", "TE", "te-IN", "hi", "hi-IN", "en-US"] {
            assert_eq!(
                seam_spacing_for_hosted_language(tag),
                SeamSpacing::AlwaysSpace,
                "tag {tag:?} must use AlwaysSpace"
            );
        }
        // Japanese is written without spaces, whichever of its scripts meet at a cut.
        for (left, right) in [
            ("です", "から"),
            ("データ", "センター"),
            ("明日", "は"),
            ("は", "東京"),
            ("コーヒー", "を"),
            ("人々", "の"),
            ("終わり。", "次"),
        ] {
            assert!(
                !needs_seam_space(SeamSpacing::MixedLatinWordBoundary, left, right),
                "{left} | {right}"
            );
        }
        // Every script mapped to MixedLatinWordBoundary must preserve adjacent native joins.
        assert!(!needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "สวัสดี",
            "ครับ"
        ));
        assert!(!needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "မြန်မာ",
            "ဘာသာ"
        ));
        assert!(!needs_seam_space(
            SeamSpacing::MixedLatinWordBoundary,
            "中文",
            "测试"
        ));

        // Burmese 10 s bounded windows (160_000 / 24_000) preserve starter-bounded multi-mark
        // NFC, TokenOnset start == end semantics, and unspaced Myanmar seam joins across cuts.
        let my_plan = AcousticWindows::bounded(160_000, 24_000)
            .unwrap()
            .plan(240_000);
        assert_eq!(my_plan.len(), 2);
        assert_eq!(my_plan[0].slice_end, 160_000);
        assert_eq!(my_plan[1].slice_start, 136_000);
        let my_pcm = vec![0.0_f32; 240_000];
        let my_rec = recognize_planned_windows_with_spacing(
            &my_pcm,
            &my_plan,
            16_000,
            seam_spacing_for_hosted_language("my"),
            |idx, _, _| {
                if idx == 0 {
                    Ok::<_, ()>(Recognition {
                        text: String::new(),
                        spans: vec![
                            onset("မြန်", 8.80),
                            onset("က", 9.10),
                            onset("\u{103A}", 9.12),
                            onset("\u{1037}", 9.14),
                            onset("မာ", 9.40),
                        ],
                    })
                } else {
                    // Window 1 starts at 8.50 s (136_000 / 16_000).
                    Ok(Recognition {
                        text: String::new(),
                        spans: vec![
                            onset("မြန်", 0.32),
                            onset("က", 0.62),
                            onset("\u{103A}", 0.64),
                            onset("\u{1037}", 0.66),
                            onset("မာ", 0.92),
                            onset("ဘာသာ", 1.80),
                        ],
                    })
                }
            },
        )
        .unwrap();
        assert!(is_nfc(&my_rec.text));
        assert_eq!(my_rec.text, "မြန်က\u{1037}\u{103A}မာဘာသာ");
        let my_joined: String = my_rec.spans.iter().map(|s| s.text.as_str()).collect();
        assert!(is_nfc(&my_joined));
        assert_eq!(my_joined, my_rec.text);
        for span in &my_rec.spans {
            assert_eq!(
                span.start, span.end,
                "TokenOnset must preserve start == end"
            );
        }
    }

    #[test]
    fn overlap_reconciliation_enforces_grapheme_and_dp_cell_bounds_and_folds_streaming() {
        // 1. Checked DP cell budget rejects zero, over-budget, and overflowing dimensions.
        assert_eq!(checked_overlap_dp_cells(0, 10, MAX_OVERLAP_DP_CELLS), None);
        assert_eq!(checked_overlap_dp_cells(10, 0, MAX_OVERLAP_DP_CELLS), None);
        assert_eq!(
            checked_overlap_dp_cells(
                MAX_OVERLAP_GRAPHEMES,
                MAX_OVERLAP_GRAPHEMES,
                MAX_OVERLAP_DP_CELLS
            ),
            Some((MAX_OVERLAP_GRAPHEMES + 1, MAX_OVERLAP_DP_CELLS))
        );
        assert_eq!(
            checked_overlap_dp_cells(
                MAX_OVERLAP_GRAPHEMES + 1,
                MAX_OVERLAP_GRAPHEMES,
                MAX_OVERLAP_DP_CELLS
            ),
            None
        );
        assert_eq!(
            checked_overlap_dp_cells(usize::MAX, 2, MAX_OVERLAP_DP_CELLS),
            None
        );
        assert_eq!(
            checked_overlap_dp_cells(usize::MAX / 2, usize::MAX / 2, MAX_OVERLAP_DP_CELLS),
            None
        );

        // 2. Bounded grapheme flattener stops cleanly at the budget without expanding huge spans.
        let huge_span = SpeechSpan {
            text: "a".repeat(MAX_OVERLAP_GRAPHEMES + 10_000),
            start: 1.0,
            end: 2.0,
            probability: None,
            precision: Precision::Word,
        };
        let huge_units = group_atomic_units(vec![huge_span]);
        assert!(flatten_graphemes_bounded(&huge_units, 0, MAX_OVERLAP_GRAPHEMES).is_none());

        let exact_span = SpeechSpan {
            text: "a".repeat(MAX_OVERLAP_GRAPHEMES),
            start: 1.0,
            end: 2.0,
            probability: None,
            precision: Precision::Word,
        };
        let exact_units = group_atomic_units(vec![exact_span]);
        assert_eq!(
            flatten_graphemes_bounded(&exact_units, 0, MAX_OVERLAP_GRAPHEMES)
                .unwrap()
                .len(),
            MAX_OVERLAP_GRAPHEMES
        );

        // 3. Over-budget overlap seam (single oversized span on each side > MAX_OVERLAP_GRAPHEMES)
        //    falls back cleanly to midpoint ownership instead of allocating an unbounded DP matrix.
        //    4 s windows, 1.5 s overlap -> win0 [0..4s], win1 [2.5..6s], cut @ 3.25 s.
        let plan = AcousticWindows::bounded(64_000, 24_000)
            .unwrap()
            .plan(96_000);
        let pcm = vec![0.0_f32; 96_000];
        let oversized_a = "x".repeat(MAX_OVERLAP_GRAPHEMES + 200);
        let oversized_b = "y".repeat(MAX_OVERLAP_GRAPHEMES + 200);
        let rec = recognize_planned_windows_with_spacing(
            &pcm,
            &plan,
            16_000,
            SeamSpacing::AlwaysSpace,
            |idx, _, _| {
                if idx == 0 {
                    Ok::<_, ()>(Recognition {
                        text: oversized_a.clone(),
                        spans: vec![fragment(&oversized_a, 2.8)],
                    })
                } else {
                    Ok(Recognition {
                        text: oversized_b.clone(),
                        spans: vec![fragment(&oversized_b, 1.1)], // global 3.6 s >= 3.25 s (skip_right == 0)
                    })
                }
            },
        )
        .unwrap();
        assert_eq!(rec.spans.len(), 2);
        assert_eq!(rec.spans[0].text, oversized_a);
        assert_eq!(rec.spans[1].text, format!(" {oversized_b}"));
        assert!(rec.spans[0].start <= rec.spans[1].start);

        // 4. Streaming window fold aborts immediately on window 1 error without decoding window 2.
        let plan3 = AcousticWindows::bounded(64_000, 24_000)
            .unwrap()
            .plan(160_000);
        assert_eq!(plan3.len(), 4);
        let pcm3 = vec![0.0_f32; 160_000];
        let mut decoded_windows = Vec::new();
        let err = recognize_planned_windows_with_spacing(
            &pcm3,
            &plan3,
            16_000,
            SeamSpacing::AlwaysSpace,
            |idx, _, _| {
                decoded_windows.push(idx);
                if idx == 1 {
                    Err("window_1_failed")
                } else {
                    Ok(Recognition {
                        text: "ok".to_owned(),
                        spans: vec![fragment("ok", 1.0)],
                    })
                }
            },
        )
        .unwrap_err();
        assert_eq!(err, "window_1_failed");
        assert_eq!(decoded_windows, vec![0, 1]);
    }
}
